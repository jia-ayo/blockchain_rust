use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::{Signer, Verifier}};
use rand_core::OsRng;

fn main() {

    let gen_signing_key= || 
        SigningKey::random(&mut OsRng)
    ;
    //generate the key pair, public key and private key
    //32 byte random number
    let signing_key = gen_signing_key();
    let mut verifying_key: Option<VerifyingKey> =None; 
    let mut gen_verifying_key = |private_key: &SigningKey| {
        verifying_key = Some(VerifyingKey::from(private_key));

    };

    gen_verifying_key(&signing_key);
    // let verifying_key = VerifyingKey::from(&signing_key);

    println!("private key: {:?}", signing_key.to_bytes());
    println!("public key: {:?}", verifying_key.unwrap().to_encoded_point(false));

    let message = b"Hello world!";

    //sign message, encrypt the message with the private key
    let signature: Signature = signing_key.sign(message);
    println!(
        "Signature: {:?}", signature
    );

    let res = verifying_key.unwrap().verify(message, &signature);
    match res {
        Ok(_) => println!("Signature verfiied ok"),
        Err(_) => println!("signatureto verify is fal")
    }
    
}


// fn get_block_search_result(result: BlockSearchResult) {
//     match result {
//         BlockSearchResult::Success(block) => {
//             println!("find given block: {:?}", block)
//         }
//         BlockSearchResult::FailOfIndex(index) => {
//             println!("Fail to find block with given index: {}", index)
//         }
//         BlockSearchResult::FailOfEmptyBlocks => {
//             println!("The blockchain is empty")
//         }
//         BlockSearchResult::FailOfPreviousHash(hash) => {
//             println!("no block has given previous hash as: {:?}", hash)
//         }
//         BlockSearchResult::FailOfBlockHash(hash) => {
//             println!("no block has nonce as : {:?}", hash)
//         }
//         BlockSearchResult::FailOfNonce(nonce) => {
//             println!("no block has nonce as: {}", nonce)
//         }
//         BlockSearchResult::FailOfTimeStamp(time_stamp) => {
//             println!("no block has time stamp as : {}", time_stamp);
//         }
//         BlockSearchResult::FailOfTransaction(transaction) => {
//             println!("no block contains given tansaction: {:?}", transaction)
//         }
//     }
// }