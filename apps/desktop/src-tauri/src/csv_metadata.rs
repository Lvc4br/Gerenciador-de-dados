use rusqlite::{params, Connection};
use std::{collections::HashMap, fs, io::{BufRead, BufReader, Cursor, Read}, path::Path};

const MAX_CSV_HEADER_BYTES: usize = 64 * 1024;

fn cell<'a>(record: &'a csv::StringRecord, headers: &HashMap<String, usize>, name: &str) -> &'a str {
    headers.get(name).and_then(|index| record.get(*index)).unwrap_or("").trim()
}

pub fn ensure_schema(connection: &Connection) -> Result<(), String> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS drawing_metadata (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            source_file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
            source_row INTEGER NOT NULL,
            filename TEXT NOT NULL DEFAULT '',
            branch TEXT NOT NULL DEFAULT '',
            candidate_title TEXT NOT NULL DEFAULT '',
            road TEXT NOT NULL DEFAULT '',
            segment TEXT NOT NULL DEFAULT '',
            scale TEXT NOT NULL DEFAULT '',
            artesp_number TEXT NOT NULL DEFAULT '',
            internal_number TEXT NOT NULL DEFAULT '',
            note TEXT NOT NULL DEFAULT '',
            raw_json TEXT NOT NULL,
            imported_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(source_file_id, source_row)
         );
         CREATE INDEX IF NOT EXISTS idx_drawing_metadata_filename ON drawing_metadata(filename);
         CREATE INDEX IF NOT EXISTS idx_drawing_metadata_internal ON drawing_metadata(internal_number);
         CREATE INDEX IF NOT EXISTS idx_drawing_metadata_artesp ON drawing_metadata(artesp_number);

         CREATE TABLE IF NOT EXISTS drawing_discrepancies (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            source_file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
            source_row INTEGER NOT NULL,
            filename TEXT NOT NULL DEFAULT '',
            branch TEXT NOT NULL DEFAULT '',
            number_in_filename TEXT NOT NULL DEFAULT '',
            number_in_titleblock TEXT NOT NULL DEFAULT '',
            revision TEXT NOT NULL DEFAULT '',
            extracted_title TEXT NOT NULL DEFAULT '',
            title_for_titleblock_number TEXT NOT NULL DEFAULT '',
            diagnosis TEXT NOT NULL DEFAULT '',
            artesp_number TEXT NOT NULL DEFAULT '',
            internal_number TEXT NOT NULL DEFAULT '',
            raw_json TEXT NOT NULL,
            imported_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(source_file_id, source_row)
         );
         CREATE INDEX IF NOT EXISTS idx_discrepancies_filename ON drawing_discrepancies(filename);
         CREATE INDEX IF NOT EXISTS idx_discrepancies_diagnosis ON drawing_discrepancies(diagnosis);"
    ).map_err(|e| e.to_string())
}

pub fn import_metadata_csv(
    connection: &Connection,
    source_file_id: i64,
    root: &Path,
    path: &Path,
) -> Result<usize, String> {
    connection.execute_batch("SAVEPOINT ged_csv_import").map_err(|e| e.to_string())?;
    let result = import_metadata_csv_inner(connection, source_file_id, root, path);
    match result {
        Ok(imported) => {
            connection.execute_batch("RELEASE SAVEPOINT ged_csv_import").map_err(|e| e.to_string())?;
            Ok(imported)
        }
        Err(error) => {
            let _ = connection.execute_batch(
                "ROLLBACK TO SAVEPOINT ged_csv_import; RELEASE SAVEPOINT ged_csv_import"
            );
            Err(error)
        }
    }
}

fn import_metadata_csv_inner(
    connection: &Connection,
    source_file_id: i64,
    root: &Path,
    path: &Path,
) -> Result<usize, String> {
    // Read only the header line to detect the delimiter. Stream the rest from disk.
    let buffered = BufReader::new(super::open_scanned_file(root, path)?);
    let mut limited_header_reader = buffered.take((MAX_CSV_HEADER_BYTES + 1) as u64);
    let mut first_line = Vec::new();
    limited_header_reader.read_until(b'\n', &mut first_line).map_err(|e| e.to_string())?;
    let mut buffered = limited_header_reader.into_inner();
    if first_line.len() > MAX_CSV_HEADER_BYTES {
        return Err(format!("Cabeçalho CSV excede o limite de {MAX_CSV_HEADER_BYTES} bytes."));
    }
    let semicolons = first_line.iter().filter(|byte| **byte == b';').count();
    let commas = first_line.iter().filter(|byte| **byte == b',').count();
    let delimiter = if semicolons >= commas { b';' } else { b',' };
    let source = Cursor::new(first_line).chain(buffered);

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(source);
    let headers_record = reader.headers().map_err(|e| e.to_string())?.clone();
    let headers: HashMap<String, usize> = headers_record.iter().enumerate()
        .map(|(index, name)| (name.trim_start_matches('\u{feff}').trim().to_lowercase(), index))
        .collect();

    let is_title_metadata = [
        "arquivo", "ramo", "candidato_a_titulo", "rodovia", "trecho",
        "escala", "desenho_artesp", "desenho_interno"
    ].iter().all(|name| headers.contains_key(*name));

    let is_discrepancy = [
        "arquivo", "ramo", "numero_no_nome", "numero_no_carimbo",
        "revisao", "titulo_extraido", "titulo_do_numero_do_carimbo", "diagnostico"
    ].iter().all(|name| headers.contains_key(*name));

    if !is_title_metadata && !is_discrepancy {
        return Err(
            "Formato de CSV não reconhecido; os metadados existentes foram preservados.".into()
        );
    }

    // A source file can change schema between imports; clear the other dataset first.
    if is_discrepancy {
        connection.execute("DELETE FROM drawing_metadata WHERE source_file_id=?1", params![source_file_id])
            .map_err(|e| e.to_string())?;
    } else {
        connection.execute("DELETE FROM drawing_discrepancies WHERE source_file_id=?1", params![source_file_id])
            .map_err(|e| e.to_string())?;
    }

    let mut imported = 0usize;
    for (index, result) in reader.records().enumerate() {
        let record = result.map_err(|e| e.to_string())?;
        let raw: HashMap<String, String> = headers.iter()
            .map(|(name, position)| (name.clone(), record.get(*position).unwrap_or("").to_string()))
            .collect();
        let raw_json = serde_json::to_string(&raw).map_err(|e| e.to_string())?;
        let source_row = (index + 2) as i64;

        if is_discrepancy {
            connection.execute(
                "INSERT INTO drawing_discrepancies(
                    source_file_id, source_row, filename, branch, number_in_filename,
                    number_in_titleblock, revision, extracted_title, title_for_titleblock_number,
                    diagnosis, artesp_number, internal_number, raw_json
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)
                 ON CONFLICT(source_file_id,source_row) DO UPDATE SET
                    filename=excluded.filename, branch=excluded.branch,
                    number_in_filename=excluded.number_in_filename,
                    number_in_titleblock=excluded.number_in_titleblock,
                    revision=excluded.revision, extracted_title=excluded.extracted_title,
                    title_for_titleblock_number=excluded.title_for_titleblock_number,
                    diagnosis=excluded.diagnosis, artesp_number=excluded.artesp_number,
                    internal_number=excluded.internal_number, raw_json=excluded.raw_json,
                    imported_at=CURRENT_TIMESTAMP",
                params![
                    source_file_id, source_row, cell(&record,&headers,"arquivo"),
                    cell(&record,&headers,"ramo"), cell(&record,&headers,"numero_no_nome"),
                    cell(&record,&headers,"numero_no_carimbo"), cell(&record,&headers,"revisao"),
                    cell(&record,&headers,"titulo_extraido"),
                    cell(&record,&headers,"titulo_do_numero_do_carimbo"),
                    cell(&record,&headers,"diagnostico"), cell(&record,&headers,"desenho_artesp"),
                    cell(&record,&headers,"desenho_interno"), raw_json
                ]
            ).map_err(|e| e.to_string())?;
        } else {
            connection.execute(
                "INSERT INTO drawing_metadata(
                    source_file_id, source_row, filename, branch, candidate_title, road,
                    segment, scale, artesp_number, internal_number, note, raw_json
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)
                 ON CONFLICT(source_file_id,source_row) DO UPDATE SET
                    filename=excluded.filename, branch=excluded.branch,
                    candidate_title=excluded.candidate_title, road=excluded.road,
                    segment=excluded.segment, scale=excluded.scale,
                    artesp_number=excluded.artesp_number, internal_number=excluded.internal_number,
                    note=excluded.note, raw_json=excluded.raw_json,
                    imported_at=CURRENT_TIMESTAMP",
                params![
                    source_file_id, source_row, cell(&record,&headers,"arquivo"),
                    cell(&record,&headers,"ramo"), cell(&record,&headers,"candidato_a_titulo"),
                    cell(&record,&headers,"rodovia"), cell(&record,&headers,"trecho"),
                    cell(&record,&headers,"escala"), cell(&record,&headers,"desenho_artesp"),
                    cell(&record,&headers,"desenho_interno"), cell(&record,&headers,"nota"),
                    raw_json
                ]
            ).map_err(|e| e.to_string())?;
        }
        imported += 1;
    }

    // A successful full import is authoritative for this source file.
    // Remove rows left behind when the CSV has fewer data records than before.
    let last_source_row = (imported + 1) as i64;
    if is_discrepancy {
        connection.execute(
            "DELETE FROM drawing_discrepancies WHERE source_file_id=?1 AND source_row>?2",
            params![source_file_id, last_source_row]
        ).map_err(|e| e.to_string())?;
    } else {
        connection.execute(
            "DELETE FROM drawing_metadata WHERE source_file_id=?1 AND source_row>?2",
            params![source_file_id, last_source_row]
        ).map_err(|e| e.to_string())?;
    }
    Ok(imported)
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);


    #[test]
    fn imports_large_csv_incrementally_and_keeps_all_rows() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(
            "CREATE TABLE files (id INTEGER PRIMARY KEY);
             INSERT INTO files(id) VALUES (1);"
        ).unwrap();
        ensure_schema(&connection).unwrap();

        let file_name = format!(
            "ged-streaming-csv-{}-{}.csv",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(file_name);
        let mut csv_data = String::from(
            "arquivo;ramo;candidato_a_titulo;rodovia;trecho;escala;desenho_artesp;desenho_interno\n"
        );
        for index in 0..10_000 {
            csv_data.push_str(&format!(
                "desenho-{index:05}.dwg;A;Titulo {index};SP-001;Trecho;1:100;ART-{index};INT-{index}\n"
            ));
        }
        fs::write(&path, csv_data).unwrap();

        let imported = import_metadata_csv(&connection, 1, path.parent().expect("fixture parent"), &path).unwrap();
        let _ = fs::remove_file(&path);
        let stored: i64 = connection.query_row(
            "SELECT COUNT(*) FROM drawing_metadata WHERE source_file_id=1",
            [], |row| row.get(0)
        ).unwrap();

        assert_eq!(imported, 10_000);
        assert_eq!(stored, 10_000);
    }

    #[test]
    fn rejects_csv_with_oversized_header_before_streaming_rows() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(
            "CREATE TABLE files (id INTEGER PRIMARY KEY);
             INSERT INTO files(id) VALUES (1);"
        ).unwrap();
        ensure_schema(&connection).unwrap();

        let file_name = format!(
            "ged-oversized-csv-header-{}-{}.csv",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(file_name);
        fs::write(&path, vec![b'A'; MAX_CSV_HEADER_BYTES + 1024]).unwrap();

        let result = import_metadata_csv(&connection, 1, path.parent().expect("fixture parent"), &path);
        let _ = fs::remove_file(&path);

        assert!(result.unwrap_err().contains("Cabeçalho CSV excede"));
    }

    #[test]
    fn unknown_csv_schema_preserves_previously_imported_metadata() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(
            "CREATE TABLE files (id INTEGER PRIMARY KEY);
             INSERT INTO files(id) VALUES (1);"
        ).unwrap();
        ensure_schema(&connection).unwrap();

        connection.execute(
            "INSERT INTO drawing_metadata(source_file_id,source_row,raw_json)
             VALUES (1,2,'{}')",
            []
        ).unwrap();
        connection.execute(
            "INSERT INTO drawing_discrepancies(source_file_id,source_row,raw_json)
             VALUES (1,2,'{}')",
            []
        ).unwrap();

        let file_name = format!(
            "ged-unknown-csv-{}-{}.csv",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(file_name);
        fs::write(&path, "coluna_desconhecida\nvalor\n").unwrap();

        let result = import_metadata_csv(&connection, 1, path.parent().expect("fixture parent"), &path);
        let _ = fs::remove_file(&path);

        assert!(result.is_err(), "CSV não reconhecido deve retornar erro explícito");

        let metadata_count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM drawing_metadata WHERE source_file_id=1",
            [],
            |row| row.get(0)
        ).unwrap();
        let discrepancy_count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM drawing_discrepancies WHERE source_file_id=1",
            [],
            |row| row.get(0)
        ).unwrap();

        assert_eq!(metadata_count, 1, "metadados de desenho devem ser preservados");
        assert_eq!(discrepancy_count, 1, "divergências devem ser preservadas");
    }
}
