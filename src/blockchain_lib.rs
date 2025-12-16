use time::OffsetDateTime;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fmt::Write;

// --------------------
// Transaction
// --------------------
#[derive(Debug, Clone, Serialize)]
pub struct Transactions {
    pub sender: String,
    pub receiver: String,
    pub amount: f32,
}

// --------------------
// Block Header
// --------------------
#[derive(Debug, Serialize)]
pub struct BlockHeader {
    pub timestamp: i64,
    pub nonce: u64,
    pub pre_hash: String,
    pub merkle: String,
    pub difficulty: usize,
}

// --------------------
// Block
// --------------------
#[derive(Serialize, Debug)]
pub struct Block {
    pub header: BlockHeader,
    pub count: u32,
    pub transactions: Vec<Transactions>,
}

// --------------------
// Blockchain
// --------------------
pub struct Chain {
    pub chain: Vec<Block>,
    current_transactions: Vec<Transactions>,
    difficulty: usize,
    miner_address: String,
    reward: f32,
}

impl Chain {
    pub fn new(miner_address: String, difficulty: usize) -> Self {
        let mut chain = Self {
            chain: Vec::new(),
            current_transactions: Vec::new(),
            difficulty,
            miner_address,
            reward: 50.0,
        };

        chain.generate_new_block(); // Genesis block
        chain
    }

    // Public mining API
    pub fn mine_block(&mut self) {
        self.generate_new_block();
    }

    fn generate_new_block(&mut self) {
        let mut header = BlockHeader {
            timestamp: OffsetDateTime::now_utc().unix_timestamp(),
            nonce: 0,
            pre_hash: self.last_hash(),
            merkle: String::new(),
            difficulty: self.difficulty,
        };

        // Mining reward
        let reward_tx = Transactions {
            sender: "Root".to_string(),
            receiver: self.miner_address.clone(),
            amount: self.reward,
        };

        let mut block = Block {
            header,
            count: 0,
            transactions: vec![reward_tx],
        };

        block.transactions.append(&mut self.current_transactions);
        block.count = block.transactions.len() as u32;
        block.header.merkle = Self::get_merkle(&block.transactions);

        Self::proof_of_work(&mut block.header);
        self.chain.push(block);
    }

    pub fn new_transaction(&mut self, sender: String, receiver: String, amount: f32) {
        self.current_transactions.push(Transactions {
            sender,
            receiver,
            amount,
        });
    }

    pub fn last_hash(&self) -> String {
        match self.chain.last() {
            Some(block) => Self::hash(&block.header),
            None => "0".repeat(64),
        }
    }

    pub fn update_difficulty(&mut self, difficulty: usize) {
        self.difficulty = difficulty;
    }

    pub fn update_reward(&mut self, reward: f32) {
        self.reward = reward;
    }

    fn get_merkle(transactions: &[Transactions]) -> String {
        let mut hashes: Vec<String> =
            transactions.iter().map(Self::hash).collect();

        if hashes.is_empty() {
            return "0".repeat(64);
        }

        while hashes.len() > 1 {
            if hashes.len() % 2 != 0 {
                hashes.push(hashes.last().unwrap().clone());
            }

            let mut new_level = Vec::new();
            for pair in hashes.chunks(2) {
                new_level.push(Self::hash(&format!("{}{}", pair[0], pair[1])));
            }

            hashes = new_level;
        }

        hashes[0].clone()
    }

    pub fn proof_of_work(header: &mut BlockHeader) {
        let target = "0".repeat(header.difficulty);

        loop {
            let hash = Self::hash(header);
            if hash.starts_with(&target) {
                println!("Block mined: {}", hash);
                break;
            }
            header.nonce += 1;
        }
    }

    pub fn hash<T: Serialize>(item: &T) -> String {
        let input = serde_json::to_string(item).unwrap();
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        bytes_to_hex(&hasher.finalize())
    }
}

// --------------------
// Utils
// --------------------
fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(&mut s, "{:02x}", b).unwrap();
    }
    s
}
