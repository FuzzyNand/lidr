

#[derive(Debug, Clone, PartialEq)]
pub enum PointerVal {
    
    
    Raw(u64),       

    
    
    Smart(SmartPtr),     
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmartPtr {
    pub id: u64,       
    pub generation: u32, 
}
