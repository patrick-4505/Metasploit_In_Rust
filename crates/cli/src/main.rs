use std::io;
use std::io::Write;

use engine::modules::test::TestModule;
use engine::{Context, Module, Registry};


fn main() {
    let mut registry = Registry::new();
    registry.register(Box::new(TestModule));

    let mut context = Context::new();
    let mut selected: Option<String> = None;

    loop {
        print!("msf > ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let cmd = input.trim().split_whitespace().collect::<Vec<&str>>();
        
        if cmd.is_empty() {
            continue;
        }

        match cmd[0] {
            "exit" => break,
            "help" => {
                println!("commandes : list, use <module>, set <cle> <valeur>, run, exit");
            }

            "list" => {
                for m in registry.list() {
                    println!("{} - {}", m.name(), m.description());
                }
            }

            "use" => {
                if cmd.len() < 2 {
                    println!("usage: use <module>");
                    continue;
                }

                match registry.get(cmd[1]) {
                    Some(_) => {
                        selected = Some(cmd[1].to_string());
                        println!("module selectionne : {}", cmd[1]);
                    }
                    None => println!("module inconnu : {}", cmd[1]),
                }
            }

            "set" => {
                if cmd.len() < 3 {
                    println!("usage: set <cle> <valeur>");
                    continue;
                }
                
                context.set(cmd[1].to_string(), cmd[2].to_string());
                println!("{} = {}", cmd[1], cmd[2]);
            }

            "run" => match &selected {
                Some(nom) => {
                    let module = registry.get(nom).unwrap();
                    match module.run(&context) {
                        Ok(()) => println!("[+] termine"),
                        Err(e) => println!("[-] erreur : {e}"),
                    }
                }

                None => println!("aucun module selectionne (use <module>)"),

            },
            _ => println!("commande inconnue"),
        }
    }
}