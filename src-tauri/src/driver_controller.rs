use std::{collections::BTreeMap, process::Command, thread, time::Duration};
use thirtyfour::error::WebDriverErrorInfo;
use thirtyfour::{error::WebDriverError, prelude::ElementQueryable, By, WebDriver, WebElement};

use thirtyfour::Key;

pub fn init_driver() {
    Command::new("./driver/msedgedriver.exe")
        .arg("--port=3333")
        .spawn()
        .expect("Falha ao iniciar");
}

pub fn stop_driver() {
    // /F → Force termination (Força o encerramento do processo).
    // /IM → Image name (Nome do processo) que será encerrado.

    let _ = Command::new("taskkill")
        .args(&["/F", "/IM", "msedgedriver.exe"])
        .output();
}

pub async fn site(param: String, driver: &WebDriver, data: &BTreeMap<String, Vec<String>>, index: usize) {
    //site:1:algo:2:    item1   item2
    if param.contains(" "){
        let v: Vec<&str> = param.split(' ').collect();
        let mut site = v[0].to_string();

        for i in 1..v.len() {
            let marcador = format!(":{}:", i);
            if v[i].starts_with("$"){
                site = site.replace(&marcador, &data.get(&v[i][1..v[i].len()].to_string()).unwrap()[index].clone());
            }
            else{
                site = site.replace(&marcador, v[i]);
            }
        }

        let _ = driver.goto(site).await;
    }
    else{
        let _ = driver.goto(param).await;
    }
}

pub async fn last_tab(_param: String, driver: &WebDriver){
    let handles = driver.windows().await.unwrap();
    let _ = driver.switch_to_window(handles.last().unwrap().clone()).await;
}

pub async fn close_tab(_param: String, driver: &WebDriver){
    let _ = driver.close_window().await;
    let handles = driver.windows().await.unwrap();
    let _ = driver.switch_to_window(handles[0].clone()).await;
}

pub async fn accept_alert(_param: String, driver: &WebDriver) {
    let _ = driver.dismiss_alert().await;
}

pub async fn enter(_param: String, element: WebElement) {
    let _ = element.send_keys(Key::Enter).await;
}

pub fn timer(param: String) {
    thread::sleep(Duration::from_secs(param.parse::<u64>().unwrap()));
}

pub async fn find(param: String, driver: &WebDriver) -> Result<WebElement, WebDriverError> {
    if param.contains(" ") {
        let v: Vec<&str> = param.split(' ').collect();

        let elements = driver.find_all(By::Css(v[0])).await;
        return elements?
            .get(v[1].parse::<usize>().unwrap())
            .cloned()
            .ok_or(WebDriverError::NoSuchElement(WebDriverErrorInfo::new(
                "No element found".to_string(),
            )));
    } else {
        return driver.find(By::Css(&param)).await;
    }
}

pub async fn find_in_element(
    param: String,
    element: &WebElement,
) -> Result<WebElement, WebDriverError> {
    let params_split: Vec<&str> = param.split(",").map(|t| t.trim()).collect();

    if params_split.len() == 2 {
        if params_split[0].starts_with(".") {
            return Ok(element
                .find_all(By::ClassName(&params_split[0][1..params_split[0].len()]))
                .await
                .ok()
                .unwrap()[params_split[1].parse::<usize>().unwrap()]
            .clone());
        } else if params_split[0].starts_with("#") {
            return Ok(element
                .find_all(By::Id(&params_split[0][1..params_split[0].len()]))
                .await
                .ok()
                .unwrap()[params_split[1].parse::<usize>().unwrap()]
            .clone());
        } else if params_split[0].starts_with("tag:") {
            return Ok(element
                .find_all(By::Tag(params_split[0].replace("tag:", "")))
                .await
                .ok()
                .unwrap()[params_split[1].parse::<usize>().unwrap()]
            .clone());
        }
    } else if params_split.len() == 1 {
        if param.starts_with(".") {
            return element.find(By::ClassName(&param[1..param.len()])).await;
        } else if param.starts_with("#") {
            return element.find(By::Id(&param[1..param.len()])).await;
        } else if param.starts_with("tag:") {
            return element.find(By::Tag(param.replace("tag:", ""))).await;
        }
    }
    element.find(By::Id(&param[1..param.len()])).await
}

pub async fn element_parent(element: &WebElement) -> Result<WebElement, WebDriverError> {
    element.parent().await
}

pub async fn find_first_input(
    param: String,
    driver: &WebDriver,
) -> Result<WebElement, WebDriverError> {
    if param.starts_with(".") {
        return driver
            .query(By::ClassName(&param[1..param.len()]))
            .with_tag("input")
            .first()
            .await;
    }
    driver.query(By::Id(&param[1..param.len()])).first().await
}

pub async fn find_first(param: String, driver: &WebDriver) -> Result<WebElement, WebDriverError> {
    if param.starts_with(".") {
        return driver
            .query(By::ClassName(&param[1..param.len()]))
            .first()
            .await;
    }
    driver.query(By::Id(&param[1..param.len()])).first().await
}

pub async fn write(
    param: String,
    element: WebElement,
    data: &BTreeMap<String, Vec<String>>,
    index: usize,
) {
    let mut to_write: String = param.clone();

    if param.starts_with("$") {
        to_write = data.get(&param[1..param.len()].to_string()).unwrap()[index].clone();
    }

    let _ = element.send_keys(to_write).await;
}

pub async fn clear(element: WebElement) {
    let _ = element.clear().await;
}

pub async fn click(element: WebElement) {
    let _ = element.click().await;
}

pub async fn get_text(element: WebElement) -> Result<String, WebDriverError> {
    element.text().await
}