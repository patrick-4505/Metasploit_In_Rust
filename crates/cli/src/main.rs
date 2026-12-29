use std::io;
use std::io::Write;


fn main() {
    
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
            "help"=> println!("{}",&cmd[0]),
            "use" => println!("{}",&cmd[0]),
            "set" => println!("{}",&cmd[0]),
            "run" => println!("{}",&cmd[0]),
            "list" => println!("{}",&cmd[0]),
            _ => println!("commande inconnue"),

}



    }


   


}
