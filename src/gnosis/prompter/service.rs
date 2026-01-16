use inquire::{Text, Select, MultiSelect, Confirm, Password, CustomType};
use miette::Result;

pub struct Prompter;

impl Prompter {
    
    pub fn input(prompt: &str, placeholder: Option<&str>) -> Result<String> {
        let mut input = Text::new(prompt);
        if let Some(p) = placeholder {
            input = input.with_placeholder(p);
        }
        Ok(input.prompt().map_err(|e| miette::miette!(e))?)
    }

    
    pub fn secret(prompt: &str) -> Result<String> {
        Ok(Password::new(prompt)
            .without_confirmation()
            .prompt()
            .map_err(|e| miette::miette!(e))?)
    }

    
    pub fn select<T: std::fmt::Display>(prompt: &str, options: Vec<T>) -> Result<T> {
        Ok(Select::new(prompt, options)
            .prompt()
            .map_err(|e| miette::miette!(e))?)
    }

    
    pub fn multi_select<T: std::fmt::Display>(prompt: &str, options: Vec<T>) -> Result<Vec<T>> {
        Ok(MultiSelect::new(prompt, options)
            .prompt()
            .map_err(|e| miette::miette!(e))?)
    }

    
    pub fn confirm(prompt: &str) -> Result<bool> {
        Ok(Confirm::new(prompt)
            .with_default(false)
            .prompt()
            .map_err(|e| miette::miette!(e))?)
    }

    
    pub fn int(prompt: &str) -> Result<i64> {
        Ok(CustomType::<i64>::new(prompt)
            .with_error_message("Please type a valid number")
            .prompt()
            .map_err(|e| miette::miette!(e))?)
    }
}
