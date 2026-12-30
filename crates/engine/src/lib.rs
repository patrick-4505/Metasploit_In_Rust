use std::collections::HashMap;
pub mod modules;


pub trait Module {
    fn name(&self) -> String;
    fn description(&self) -> String;
    fn run(&self, context: &Context) -> Result<(), String>;
}


pub struct Context { options: HashMap<String, String> }
pub struct Registry { modules: HashMap<String, Box<dyn Module>> }


impl Context {
    pub fn new() -> Context {
        Context {
            options: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: String) {
        self.options.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.options.get(key)
    }
}


impl Registry {
    pub fn new() -> Registry {
        Registry {
            modules: HashMap::new(),
        }
    }

    pub fn register(&mut self, module: Box<dyn Module>) {
        let name = module.name();
        self.modules.insert(name, module);
    }

    pub fn get(&self, name: &str) -> Option<&Box<dyn Module>> {
        self.modules.get(name)
    }

    pub fn list(&self) -> Vec<&Box<dyn Module>> {
        self.modules.values().collect()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    struct FakeModule;

    impl Module for FakeModule {
        fn name(&self) -> String {
            "fake".to_string()
        }
        fn description(&self) -> String {
            "module de test".to_string()
        }
        fn run(&self, _context: &Context) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn registre_retrouve_module() {
        let mut registry = Registry::new();
        registry.register(Box::new(FakeModule));
        assert!(registry.get("fake").is_some());
    }

    #[test]
    fn context_pose_et_lit() {
        let mut ctx = Context::new();
        ctx.set("RHOST".to_string(), "127.0.0.1".to_string());
        assert_eq!(ctx.get("RHOST"), Some(&"127.0.0.1".to_string()));
        assert_eq!(ctx.get("RPORT"), None);
    }
}