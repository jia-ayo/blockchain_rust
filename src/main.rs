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
    // let mut block_chain = BlockChain::new();
    // println!("Block chain:{:?}", block_chain);
    // block_chain.print();

    // let previous_hash = block_chain.last_block().hash();
    // let hash_to_find = previous_hash.clone();

    // block_chain.create_block(1, previous_hash);
    // block_chain.print();

    // let tx = Transaction::new(
    //     "sender".as_bytes().to_vec(),
    //     "recipient".as_bytes().to_vec(),
    //     100,
    // );

    // println!("transaction for display trait: {}", tx);

    // println!("transaction before serielization: {:?}", tx);
    // let tx_bin = tx.serialization();
    // println!("bin of tx: {:?}", tx_bin);

    // let tx_1 = Transaction::deserialization(tx_bin);
    // println!("transaction from bin: {:?}", tx_1);
    // block_chain.add_transaction(&tx);

    // let previous_hash = block_chain.last_block().hash();
    // block_chain.create_block(2, previous_hash);
    // block_chain.print();

    // let result = block_chain.search_block(BlockSearch::SearchByIndex(1));
    // get_block_search_result(result);
    // let result = block_chain.search_block(BlockSearch::SearchByIndex(5));
    // get_block_search_result(result);
    // let result = block_chain.search_block(BlockSearch::SearchByPreviousHash(hash_to_find));
    // get_block_search_result(result);

    let mut block = Block::new(0,"previouse hash".as_bytes().to_vec() );
    println!("block before +=1 is :{:?}", block);
    block += 1;
    println!("block after +=1 is :{:?}", block )

}
