use p256::ecdsa::{
    signature::{Signer, Verifier},
    Signature, SigningKey, VerifyingKey,
};
use rand_core::OsRng;
use sha2::{Sha256, Digest};
use ripemd160::{Ripemd160, Digest as RipDigest};
pub struct Wallet {
    pub signing_key: SigningKey,
    pub verifying_key: VerifyingKey,
    address: String,
}

/*
1. do sha256 hash on the x,y of public key
2. do ripemd160 hash on the result of step 1 and we will get 20 bytes result
3. add version byte in front of the result of step 2 (0x00 for mainnet)
4. do sha256 hash on the result of step 3
5. do sha256 hash on the result of step 4
6. take the first 4 bytes of the result of step 5 as checksum
7. append the 4 bytes checksum from step 6 at the end of the result from step 3
8. encord result from step 7 by base58
*/

impl Wallet {
    pub fn new() -> Self {
        let signing_key = SigningKey::random(&mut OsRng);
        let verifying_key = signing_key.verifying_key().clone();
        let mut address = String::new();
        let mut gen_address = || {
            let key_points = verifying_key
                .to_encoded_point(false); // uncompressed form
            if let (Some(x), Some(y)) = (key_points.x(), key_points.y()) {
                let mut pub_key_bytes = Vec::with_capacity(x.len() + y.len());
                pub_key_bytes.extend_from_slice(x);
                pub_key_bytes.extend_from_slice(y);
                //sha256 on public key 
                let hash = Sha256::digest(&pub_key_bytes);
                //ripemd160 on the result of sha256
                let mut hasher = Ripemd160::new();
                hasher.update(&hash);
                let mut hash_result =  hasher.finalize().to_vec();
                //add version byte in front of ripemd160 result
                hash_result.insert(0, 0x00);
                //sha256 on the previous result
                let hash2= Sha256::digest(&hash_result);
                //sha256 on the previous sha256 result
                let hash3= Sha256::digest(&hash2);
                //take first 4 bytes as checksum
                let checksum = &hash3[..4];
                //add the checksum to the end of extenefed ripemd160 result
                let full_hash = [hash_result, checksum.to_vec()].concat();
                //base58 encode the final result
                address = bs58::encode(full_hash).into_string();
              } else {

            }
        };
        gen_address();

        Self {
            signing_key,
            verifying_key,
            address
        }
    }

    pub fn private_key_str(&self) -> String {
        //convert the private key into hex string
        hex::encode(self.signing_key.to_bytes())
    }

    pub fn public_key_str(&self) -> String {
        let key_points = self.verifying_key.to_encoded_point(false);
        if let (Some(x), Some(y)) = (key_points.x(), key_points.y()) {
            let pub_str = hex::encode(x) + hex::encode(y).as_str();
            pub_str
        } else {
            String::new()
        }
    }

    pub fn get_address(&self) -> String {
        self.address.clone()
    }
}
