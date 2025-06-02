use std::time::SystemTime;

use sha2::{Digest, Sha256};

#[derive(Debug)]
pub struct Block {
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
    pub fn new(nonce: i32, previous_hash: Vec<u8>) -> Self {
        //the methos will take control of the input previous_hash
        let timw_now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();
        Block {
            nonce: nonce,
            previous_hash: previous_hash,
            transactions: Vec::<Vec<u8>>::new(),
            time_stamp: timw_now.as_nanos(),
        } // do not add semiclon because we want to return thr object
    }

    //struct methos which is need to read or write to fields of the struct
    //self which reference to the strct instance

    pub fn print(&self) {
        //format value has hex
        println!("timestamp: {:x}", self.time_stamp);
        //format integer
        println!("nonce: {}", self.nonce);
        //print vector, ask compiler to do it
        println!("previouse hash: {:?}", self.previous_hash);
        println!("transactions: {:?}", self.transactions);
    }

    pub fn hash(&self) -> Vec<u8> {
        let mut bin = Vec::<u8>::new();
        bin.extend(self.nonce.to_be_bytes());
        bin.extend(self.previous_hash.clone());
        bin.extend(self.time_stamp.to_be_bytes());

        for tx in self.transactions.iter() {
            bin.extend(tx.clone());
        }

        let mut hasher =Sha256::new();
        hasher.update(bin);
        hasher.finalize().to_vec()


    }
}

#[derive(Debug)]
pub struct BlockChain {
    transaction_pool: Vec<Vec<u8>>,
    chain: Vec<Block>,
}

impl BlockChain {
    pub fn new() -> Self {
        let mut bc = BlockChain {
            transaction_pool: Vec::<Vec<u8>>::new(),
            chain: Vec::<Block>::new(),
        };

        bc.create_block(0, vec![0 as u8; 32]);

        bc
    }

    pub fn create_block(&mut self, nonce: i32, previouse_hash: Vec<u8>) {
        let b = Block::new(nonce, previouse_hash);
        self.chain.push(b);
    }

    pub fn print(&self) {
        /*
        using iterator to loop over the vector, it is complicate and powerfull
         */
        for (i, block) in self.chain.iter().enumerate() {
            println!("{} chain {} {}", "=".repeat(25), i, "=".repeat(25));
            block.print();
        }
        println!("{}", "*".repeat(25));
    }

    pub fn last_block(&self) -> &Block {
        if self.chain.len() > 1 {
            return &self.chain[self.chain.len()-1]; 
        }
        &self.chain[0]
    }
}
