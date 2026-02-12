use std::{
    env,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

use sha1::{Digest, Sha1};

const SHA1_HEX_STRING_LENGTH: usize = 40;

fn main() -> Result<(), Box<dyn Error>>{

    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        println!("Usage:");
        println!("sha1_cracker: <wordlist.txt> <sha1_hash>");
        return Ok(());
    }

    // normalize input hash to lowercase.
    let hash_to_crack = args.get(2).ok_or("Missing sha1 hash argument")?.trim().to_lowercase();

    // validate the hex string. 
    if hash_to_crack.len() != SHA1_HEX_STRING_LENGTH {
        return Err("sha1 hash is not valid".into());
    }

    //decode the hex into raw bytes ONCE.
    let target_hash = hex::decode(&hash_to_crack)?;

    let wordlist_file = File::open(&args[1])?;
    let reader = BufReader::new(&wordlist_file);

    for line in reader.lines() {
        let line = line?;
        let common_password = line.trim();
        
        // compute sha1 digest raw bytes
        let digest = Sha1::digest(common_password.as_bytes());

        // compute raw bytes instead of hex strings 

        if digest[..] == target_hash[..] {
        println!("Password Found: {}", &common_password);
            return Ok(());
        }  

    }

    println!("password not found in wordlist :(");
    Ok(()) 
}
