use crate::{Context, Module};

pub struct TestModule;

impl Module for TestModule{
    fn name(&self) -> String{
        "Test".to_string()
    }

    fn description(&self) -> String{
        "c'est un module de test".to_string()
    }

    fn run(&self, _context: &Context) -> Result<(), String>{
        println!("c'est good");
        Ok(())
    }
}