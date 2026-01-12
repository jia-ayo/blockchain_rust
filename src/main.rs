pub mod blockchain;
use crate::blockchain::{Block, Serilization, transaction::Transaction};
use blockchain::{BlockChain, BlockSearch, BlockSearchResult};

fn get_block_search_result(result: BlockSearchResult) {
    match result {
        BlockSearchResult::Success(block) => {
            println!("find given block: {:?}", block)
        }
        BlockSearchResult::FailOfIndex(index) => {
            println!("Fail to find block with given index: {}", index)
        }
        BlockSearchResult::FailOfEmptyBlocks => {
            println!("The blockchain is empty")
        }
        BlockSearchResult::FailOfPreviousHash(hash) => {
            println!("no block has given previous hash as: {:?}", hash)
        }
        BlockSearchResult::FailOfBlockHash(hash) => {
            println!("no block has nonce as : {:?}", hash)
        }
        BlockSearchResult::FailOfNonce(nonce) => {
            println!("no block has nonce as: {}", nonce)
        }
        BlockSearchResult::FailOfTimeStamp(time_stamp) => {
            println!("no block has time stamp as : {}", time_stamp);
        }
        BlockSearchResult::FailOfTransaction(transaction) => {
            println!("no block contains given tansaction: {:?}", transaction)
        }
    }
}

fn main() {
    let my_blockchain_address = "my blockchain address";
    let mut block_chain = BlockChain::new(my_blockchain_address.into());
    block_chain.print();

    block_chain.add_transaction(&Transaction::new( "A".into(), "B".into(), 1));
    block_chain.mining();
    block_chain.print();

    block_chain.add_transaction(&Transaction::new( "C".into(), "D".into(), 4));
    block_chain.add_transaction(&Transaction::new( "X".into(), "Y".into(), 3));
    block_chain.mining();
    block_chain.print();

    println!("value for miner: {}", block_chain.calculate_total_amount(my_blockchain_address.into()));
    println!("value for A: {}", block_chain.calculate_total_amount("A".into()));
    println!("value for C: {}", block_chain.calculate_total_amount("C".into()));
    println!("value for D: {}", block_chain.calculate_total_amount("D".into()));

    
}
