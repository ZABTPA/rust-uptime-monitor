use crate::models::{Service, ServiceConfig};
use std::io::ErrorKind;
use std::{env, fs};
use std::path::PathBuf;

pub fn save_service(service: &[Service]) -> Result<(), String> {
    let mut configs: Vec<ServiceConfig> = Vec::new();

    let path = config_path()?;

    //Перебераем Сервисы
    for u in service.iter() {
        let config = ServiceConfig {
            //клонируем для дальнейшей записи в JSON
            name: u.name.clone(), 
            url: u.url.clone(),
        };
        
        //добавляем в вектор с конфигом сервисов
        configs.push(config);
    }

    //Вытаскиваем строку из configs
    let json = serde_json::to_string_pretty(&configs).map_err(|e|e.to_string())?;

    //записываем её в service.json вместе с обработкой и выводом ошибки
    fs::write(path, json).map_err(|e|e.to_string())?;

    Ok(())
}

pub fn load_services() -> Result<Vec<Service>, String> {
    //Создаём пустой вектор который собираемся вернуть
    let mut services: Vec<Service> = Vec::new();

    let path = config_path()?;

    //чтение и проверка на наличие файла
    //файла нет - ретёрн с пустым вектором
    //извлекаем строку из Result
    let content = fs::read_to_string(path);

    let json = match content {
        Ok(n) => n,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e.to_string())
    };

    //извлекаем вектор из Result
    //парсим в Вектор СервисКонфиг 
    let Ok(config) = serde_json::from_str::<Vec<ServiceConfig>>(&json) else {
        return Err("fuck fucking fuck".to_string());
    };

    //Перебираем вектор 
    for i in config {
        let a = Service::new(i.name, i.url);
        services.push(a);
    };

    //возвращаем вектор
    Ok(services)
}

fn config_path() -> Result<PathBuf, String>{
    //находим путь к localappdata
    //Получаем String
    let appdata = env::var("LOCALAPPDATA").map_err(|e| e.to_string())?;
    
    //Создаём директорию UptimeMonitor в localappdata
    let path = PathBuf::from(&appdata).join("UptimeMonitor");
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;

    //в директории UptimeMonitor формируем путь к service.json
    let serv = path.join("service.json");

    Ok(serv)
}