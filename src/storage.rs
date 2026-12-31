use crate::models::{Service, ServiceConfig};
use std::io::ErrorKind;
use std::{env, fs};
use std::path::PathBuf;

pub fn save_service(service: &[Service]) {
    let mut configs: Vec<ServiceConfig> = Vec::new();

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
    let Ok(json) = serde_json::to_string_pretty(&configs) else {
        println!("fail to write");
        return;
    };

    //записываем её в service.json вместе с обработкой и выводом ошибки
    if let Err(e) = fs::write(config_path(), json) {
        println!("Failed to save services: {e}");
    }
}

pub fn load_services() -> Result<Vec<Service>, String> {
    //Создаём пустой вектор который собираемся вернуть
    let mut services: Vec<Service> = Vec::new();

    //чтение и проверка на наличие файла
    //файла нет - ретёрн с пустым вектором
    //извлекаем строку из Result
    let content = fs::read_to_string(config_path());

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

fn config_path() -> PathBuf{
    //находим путь к localappdata
    //Получаем String
    let appdata = env::var("LOCALAPPDATA").expect("LOCALAPPDATA is not available");
    
    //Создаём директорию UptimeMonitor в localappdata
    let path = PathBuf::from(&appdata).join("UptimeMonitor");
    fs::create_dir_all(&path).expect("failed to create derictorie");

    //в директории UptimeMonitor формируем путь к service.json
    let serv = path.join("service.json");

    serv
}