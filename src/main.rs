
pub mod blockchain;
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
        BlockSearchResult::FailOfNonce(nonce)=> {
            println!("no block has nonce as: {}", nonce)
        }
        BlockSearchResult::FailOfTimeStamp(time_stamp) => {
            println!("no block has time stamp as : {}", time_stamp);
        }
        BlockSearchResult::FailOfTransaction(transaction) =>{
            println!("no block contains given tansaction: {:?}", transaction)
        }
    }
}

fn main() {
    let mut block_chain = BlockChain::new();
    println!("Block chain:{:?}", block_chain);
    block_chain.print();

    let previous_hash = block_chain.last_block().hash();
    let hash_to_find = previous_hash.clone();


    block_chain.create_block(1, previous_hash);
    block_chain.print();
    let previous_hash = block_chain.last_block().hash();

    block_chain.create_block(2, previous_hash);
    block_chain.print();

    let result = block_chain.search_block(BlockSearch::SearchByIndex(1));
    get_block_search_result(result);
    let result = block_chain.search_block(BlockSearch::SearchByIndex(5));
    get_block_search_result(result);
    let result = block_chain.search_block(BlockSearch::SearchByPreviousHash(hash_to_find));
    get_block_search_result(result);

}
