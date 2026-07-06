use std::{collections::BTreeMap, fs::File, io::Read};

use thirtyfour::{WebDriver, WebElement};

use crate::{
    data_controller::{extract_keys, load},
    driver_controller::{
        clear, click, element_parent, find, find_first, find_first_input, find_in_element,
        get_text, site, timer, write, enter, last_tab, close_tab, accept_alert
    },
};

pub struct LoopData {
    pub loop_times: i32,
    pub loop_instructions: Vec<String>,
}

pub fn read_content(path: &str) -> String {
    let mut content: String = String::new();

    // Abre o arquivo
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) => {
            panic!("Não foi possível abrir o arquivo: {}", e);
        }
    };

    // Leia o conteúdo do arquivo para o buffer
    match file.read_to_string(&mut content) {
        Ok(_) => {}
        Err(e) => {
            panic!("Erro ao ler o arquivo: {}", e);
        }
    }

    return content;
}

pub async fn execute_content(content: String, driver: &WebDriver) {
    let mut text_read = "".to_string();
    let mut current_command: String = "".to_string();
    let mut current_data_index: usize = 0;
    let mut data: BTreeMap<String, Vec<String>> = BTreeMap::new();

    // let capabilities = DesiredCapabilities::edge();

    // let driver = WebDriver::new("http://localhost:3333", capabilities).await.ok().unwrap();
    let mut element: Option<WebElement> = None;

    let mut loop_data: Option<LoopData> = None;
    let mut is_reading_loop: bool = false;
    let mut element_text: String = "".to_string();

    for c in content.chars() {
        if c == '(' {
            current_command = text_read;
            text_read = "".to_string();
            continue;
        } else if c == ')' {
            if is_reading_loop {
                match loop_data {
                    Some(ref mut l) => {
                        l.loop_instructions.push(format!(
                            "{}({})",
                            current_command,
                            text_read.clone()
                        ));
                    }
                    None => {}
                }
            }

            match current_command.as_str() {
                "load" => {
                    data = extract_keys(load(text_read));
                }
                "enter" => match element {
                    Some(ref e) => {
                        enter(text_read, e.clone()).await;
                    }
                    None => {}
                }
                "print" => {
                    let mut to_write: String = text_read.clone();
                    if text_read.starts_with("$") {
                        to_write = data.get(&text_read[1..text_read.len()].to_string()).unwrap()[current_data_index].clone();
                    }
                    println!("{}", to_write);
                }
                "last_tab" => {
                    last_tab(text_read, &driver).await;
                }
                "close_tab" => {
                    close_tab(text_read, &driver).await;
                }
                "accept_alert" => {
                    accept_alert(text_read, &driver).await;
                }
                "site" => {
                    site(text_read, &driver, &data, current_data_index).await;
                }
                "timer" => {
                    timer(text_read);
                }
                "find" => {
                    element = Some(find(text_read, &driver).await.ok().unwrap());
                }
                "find_first" => {
                    element = Some(find_first(text_read, &driver).await.ok().unwrap());
                }
                "find_first_input" => {
                    element = Some(find_first_input(text_read, &driver).await.ok().unwrap());
                }
                "write" => match element {
                    Some(ref e) => {
                        write(text_read, e.clone(), &data, current_data_index).await;
                    }
                    None => {}
                },
                "click" => match element {
                    Some(ref e) => {
                        click(e.clone()).await;
                    }
                    None => {}
                },
                "next_data" => {
                    current_data_index += 1;
                }
                "previous_data" => {
                    current_data_index -= 1;
                }
                "loop" => {
                    loop_data = Some(LoopData {
                        loop_times: text_read.parse::<i32>().unwrap() - 1,
                        loop_instructions: Vec::new(),
                    });
                    is_reading_loop = true;
                }
                "again" => {
                    is_reading_loop = false;
                    match loop_data {
                        Some(ref mut l) => {
                            execute_loop(l, &data, &mut current_data_index, &driver, &mut element)
                                .await;
                        }
                        None => {}
                    }
                    loop_data = None;
                }
                "clear" => match element {
                    Some(ref e) => {
                        clear(e.clone()).await;
                    }
                    None => {}
                },
                "get_text" => match element {
                    Some(ref e) => {
                        element_text = get_text(e.clone()).await.ok().unwrap();
                    }
                    None => {}
                },
                "show_text" => {
                    println!("{}", element_text);
                }
                "find_in_element" => match element {
                    Some(ref e) => {
                        element = Some(find_in_element(text_read, e).await.ok().unwrap())
                    }
                    None => {}
                },
                "get_parent" => match element {
                    Some(ref e) => element = Some(element_parent(&e).await.ok().unwrap()),
                    None => {}
                },
                _ => {}
            }

            text_read = "".to_string();
            continue;
        }

        if c == '\n' {
            text_read = "".to_string();
            continue;
        }

        text_read += &c.to_string();
    }
}

pub async fn execute_loop(
    lp: &mut LoopData,
    data: &BTreeMap<String, Vec<String>>,
    data_index: &mut usize,
    driver: &WebDriver,
    element: &mut Option<WebElement>,
) {
    let mut text_read = "".to_string();
    let mut current_command: String = "".to_string();
    let mut element_text: String = "".to_string();

    for _ in 0..lp.loop_times {
        for line in lp.loop_instructions.clone() {
            for c in line.chars() {
                if c == '(' {
                    current_command = text_read;
                    text_read = "".to_string();
                    continue;
                } else if c == ')' {
                    match current_command.as_str() {
                        "enter" => match element {
                            Some(ref e) => {
                                enter(text_read, e.clone()).await;
                            }
                            None => {}
                        }
                        "print" => {
                            let mut to_write: String = text_read.clone();
                            if text_read.starts_with("$") {
                                to_write = data.get(&text_read[1..text_read.len()].to_string()).unwrap()[*data_index].clone();
                            }
                            println!("{}", to_write);
                        }
                        "last_tab" => {
                            last_tab(text_read, &driver).await;
                        }
                        "close_tab" => {
                            close_tab(text_read, &driver).await;
                        }
                        "accept_alert" => {
                            accept_alert(text_read, &driver).await;
                        }
                        "site" => {
                            site(text_read, &driver, &data, *data_index).await;
                        }
                        "timer" => {
                            timer(text_read);
                        }
                        "find" => {
                            *element = Some(find(text_read, &driver).await.ok().unwrap());
                        }
                        "find_first" => {
                            *element = Some(find_first(text_read, &driver).await.ok().unwrap());
                        }
                        "find_first_input" => {
                            *element =
                                Some(find_first_input(text_read, &driver).await.ok().unwrap());
                        }
                        "write" => match element {
                            Some(ref e) => {
                                write(text_read, e.clone(), &data, *data_index).await;
                            }
                            None => {}
                        },
                        "click" => match element {
                            Some(ref e) => {
                                click(e.clone()).await;
                            }
                            None => {}
                        },
                        "next_data" => {
                            *data_index += 1;
                        }
                        "previous_data" => {
                            *data_index -= 1;
                        }
                        "clear" => match element {
                            Some(ref e) => {
                                clear(e.clone()).await;
                            }
                            None => {}
                        },
                        "get_text" => match element {
                            Some(ref e) => {
                                element_text = get_text(e.clone()).await.ok().unwrap();
                            }
                            None => {}
                        },
                        "show_text" => {
                            println!("{}", element_text);
                        }
                        "find_in_element" => match element {
                            Some(ref e) => {
                                *element = Some(find_in_element(text_read, e).await.ok().unwrap())
                            }
                            None => {}
                        },
                        "get_parent" => match element {
                            Some(ref e) => *element = Some(element_parent(&e).await.ok().unwrap()),
                            None => {}
                        },
                        _ => {}
                    }

                    text_read = "".to_string();
                    continue;
                }

                if c == '\n' {
                    text_read = "".to_string();
                    continue;
                }

                text_read += &c.to_string();
            }
        }
    }
}
