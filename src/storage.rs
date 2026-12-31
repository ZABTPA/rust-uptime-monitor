use crate::models::{Service, ServiceConfig};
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

pub fn load_services() -> Vec<Service> {
    //Создаём пустой вектор который собираемся вернуть
    let mut services: Vec<Service> = Vec::new();

    //чтение и проверка на наличие файла
    //файла нет - ретёрн с пустым вектором
    //извлекаем строку из Result
    let Ok(content) = fs::read_to_string(config_path()) else {
        println!("file not found");
        return vec![];
    };

    //извлекаем вектор из Result
    //парсим в Вектор СервисКонфиг 
    let Ok(deser) = serde_json::from_str::<Vec<ServiceConfig>>(&content) else {
        println!("SOMETHING WRING I DONT GIVE A FUCK");
        return vec![];
    };

    //Перебираем вектор 
    for i in deser {
        let a = Service::new(i.name, i.url);
        services.push(a);
    };

    //возвращаем вектор
    services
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