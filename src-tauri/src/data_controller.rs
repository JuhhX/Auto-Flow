use std::collections::BTreeMap;

use calamine::{open_workbook, Reader, Xlsx};

pub fn load(param: String) -> Option<Xlsx<std::io::BufReader<std::fs::File>>> {
    // let workbook: Xlsx<_> = open_workbook(format!("./{}.xlsx", param)).ok().unwrap();
    let workbook: Xlsx<_> = open_workbook(format!("{}", param)).ok().unwrap();
    Some(workbook)
}

pub fn extract_keys(
    file: Option<Xlsx<std::io::BufReader<std::fs::File>>>,
) -> BTreeMap<String, Vec<String>> {
    let mut data: BTreeMap<String, Vec<String>> = BTreeMap::new();

    match file {
        Some(mut d) => {
            let sheet_name: String = d.sheet_names()[0].clone();
            let range = d.worksheet_range(&sheet_name).ok().unwrap();

            let mut columns_names: Vec<String> = Vec::new();
            let mut current_column: usize = 0;
            let mut max_column: usize = 0;
            let mut is_name_row: bool = true;

            for row in range.rows() {
                for cell in row {
                    if is_name_row {
                        columns_names.push(cell.to_string());
                        data.insert(cell.to_string(), Vec::new());
                        max_column += 1;
                    } else {
                        data.get_mut(&columns_names[current_column])
                            .unwrap()
                            .push(cell.to_string());
                        current_column += 1;

                        if current_column >= max_column {
                            current_column = 0;
                        }
                    }
                }

                if is_name_row {
                    is_name_row = false;
                }
            }
        }
        None => {}
    }

    data
}
