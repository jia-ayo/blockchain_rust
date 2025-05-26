use std::time::SystemTime;

#[derive(Debug)]
struct Block  {
    nonce: i32,
    previous_hash: Vec<u8>,
    time_stamp: u128,
    transactions: Vec<Vec<u8>>,
    //lot of methods here, scroll up to see the defination of the struct 
}

/*
CamelCase for name of struct, snake_case for name fielda
*/

impl Block {
    //metods for the struct, class methods 
    //Two kinds of method, one kind method which not reading or 
    //writing into fiels of the block
    //Self is alias name for object, if we change the name of the struct 
    //then we don't need to change the name inside here
    fn new(nonce: i32, previous_hash: Vec<u8>) -> Self {
        //the methos will take control of the input previous_hash
        let timw_now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();
        Block {
            nonce: nonce,
            previous_hash: previous_hash,
            transactions: Vec::<Vec<u8>>::new(),
            time_stamp: timw_now.as_nanos()
        }// do not add semiclon because we want to return thr object
    }

    //struct methos which is need to read or write to fields of the struct 
    //self which reference to the strct instance

    fn print(&self){
        //format value has hex 
        println!("timestamp: {:x}", self.time_stamp);
        //format integer
        println!("nonoce: {}", self.nonce);
        //print vector, ask compiler to do it
        println!("previouse hash: {:?}", self.previous_hash);
        println!("transactions: {:?}", self.transactions);


    }
}


fn main() {
    //convert string to byte array
    let b = Block::new(0, "this is ou rifrst block!".to_string().into_bytes());
    b.print();
    println!("the first block is: {:?}", b)
}
