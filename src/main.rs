use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

fn main() {
    loop {

        /*
           prints out the name of the shell and forces the cursor on the same line instead of starting on a new line after user presses enter.
        */
        print!("my-shell> ");
        io::stdout().flush().unwrap();

        
        //let mut input = String::new();
        //io::stdin().read_line(&mut input).unwrap();
        let mut input = String::new();
        match io::stdin().read_line(&mut input){
            Ok(0) => {
                println!();
                break;
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("my-shell: read error: {}", e);
                break;
            }
        }

        /*
           trims the input by leading and trailing whites spaces, then returns a string slice of the remaining values
        */
        let mut stripped = input.split_whitespace();

        /*
           .next() is called on stripped which is the iterator created above ^. this advances the iterator to the next value and returns it
        */
        let Some(command) = stripped.next() else {
            continue;
        };

        /*
           gathering the actual arguments passed, can be multiple
        */
        let arguments: Vec<&str> = stripped.collect();

        /*
           here i am matching commands passed and immediately telling the program how to execute.
           on exit, we break the program and exit the shell.
           on cd, i take the first argument from the slice above, copy it then prioritizes handling it vs lazily handling it.
        */
        match command {
            "exit" => break,
            "cd" => {
                let target = arguments.first().copied().unwrap_or("/");
                let root = Path::new(target);
                if let Err(e) = env::set_current_dir(root) {
                    eprintln!("cd: {}", e);
                }
            }
            _ => 
            match Command::new(command).args(&arguments).spawn() {
                Ok(mut child) => {
                    let _ = child.wait();
                }
                Err(e) => eprintln!("{}: command not found ({})", command, e),
            },
        }

        
    }
}
