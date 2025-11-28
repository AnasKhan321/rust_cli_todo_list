use clap::{Command, arg};
extern crate redis;
use redis::{Client, Commands, Connection};
use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Serialize, Deserialize, Debug)]
struct Todo {
    pub id: u64,
    pub work: String,
    pub isdone: bool,
}

fn main() {
    let mut con = get_redis_connection();

    let all_data: Result<String, redis::RedisError> = con.get("all_data");

    let json_string = all_data.unwrap_or("[]".to_string());

    let mut todos: Vec<Todo> = serde_json::from_str(&json_string).unwrap();

    let matches = Command::new("Crudapp")
        .arg(
            arg!(--write <VALUE>)
                .id("write")
                .value_parser(clap::value_parser!(bool)),
        )
        .arg(
            arg!(--read <VALUE>)
                .id("read")
                .value_parser(clap::value_parser!(bool)),
        )
        .arg(
            arg!(--delete <VALUE>)
                .id("delete")
                .value_parser(clap::value_parser!(bool)),
        )
        .arg(
            arg!(--update <VALUE>)
                .id("update")
                .value_parser(clap::value_parser!(bool)),
        )
        .arg(
            arg!(--work <VALUE>)
                .id("work")
                .value_parser(clap::value_parser!(String)),
        )
        .arg(
            arg!(--id <VALUE>)
                .id("id")
                .value_parser(clap::value_parser!(u64)),
        )
        .arg(
            arg!(--isdone <VALUE>)
                .id("isdone")
                .value_parser(clap::value_parser!(bool)),
        )
        .get_matches();

    if matches!(matches.get_one::<bool>("write"), Some(&true)) {
        let work = matches
            .get_one::<String>("work")
            .expect("work is require so you can create");
        let id = matches
            .get_one::<u64>("id")
            .expect("id is required to create ");

        let todo = Todo {
            isdone: false,
            id: *id,
            work: String::from(work),
        };

        todos.push(todo);
    } else if matches!(matches.get_one::<bool>("read"), Some(&true)) {
        for item in todos.iter() {
            println!("{:?}", item)
        }
    } else if matches!(matches.get_one::<bool>("delete"), Some(&true)) {
        let id = matches
            .get_one::<u64>("id")
            .expect("id is required when you are deleting something");

        let mut index: Option<u64> = None;

        let mut currentindex = 0;

        for item in todos.iter() {
            if item.id == *id {
                index = Some(currentindex);
            }

            currentindex += 1;
        }

        if let Some(i) = index {
            todos.remove(i as usize);
        } else {
            println!("No todo find with the id of {}", *id);
        }
    } else if matches!(matches.get_one::<bool>("update"), Some(&true)) {
        let id = matches
            .get_one::<u64>("id")
            .expect("if you want to update give me the ");

        let value = matches
            .get_one::<String>("work")
            .expect("if you want to update give me work");
        let isdone = matches
            .get_one::<bool>("isdone")
            .expect("is done shoudl be there if you want to udpate");

        if let Some(index) = todos.iter().position(|todo| todo.id == *id) {
            todos[index] = Todo {
                id: *id,
                work: value.clone(),
                isdone: *isdone,
            };
            println!("Todo updated!");
        } else {
            println!("No todo found with id {}", id);
        }
    }

    let updates_todo = serde_json::to_string(&todos).unwrap();

    let () = con.set("all_data", updates_todo).unwrap();
}

fn get_redis_connection() -> Connection {
    let client: Client = redis::Client::open(
        "",
    ).unwrap();

    let connection = client.get_connection().unwrap();

    return connection;
}