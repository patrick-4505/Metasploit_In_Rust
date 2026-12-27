use std::collections::HashMap;

trait Module{ 
    
    fn name(&self) -> String;
    fn description(&self) -> String;
    fn run(&self, context : &Context) -> Result<(), String>; 
    

}


struct Context { options : HashMap<String, String> } 
struct Registry { modules: HashMap<String, Box<dyn Module>> }
    

impl Context {
    fn new() -> Context {
        Context {
            options: HashMap::new(),
        }
    }

    fn set(&mut self, key: String, value: String) {
        self.options.insert(key, value);
    }

    fn get(&self, key: &str) -> Option<&String> {
        self.options.get(key)
    }
}

