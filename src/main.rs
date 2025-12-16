mod blockchain_lib;

use blockchain_lib::{Chain, Block};
use colored::*;
use prettytable::{row, Table};
use std::io::{self, Write};

// --------------------
// Helper Functions
// --------------------
fn read_input(prompt: &str) -> String {
    print!("{}", prompt.green());
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn read_number<T: std::str::FromStr>(prompt: &str) -> T {
    loop {
        let input = read_input(prompt);
        match input.parse::<T>() {
            Ok(val) => break val,
            Err(_) => println!("{}", "Invalid input, try again.".red()),
        }
    }
}

fn display_block(block: &Block, index: usize) {
    println!("{}", format!("--- Block {} ---", index).bright_magenta());
    println!("Prev Hash: {}", block.header.pre_hash);
    println!("Merkle Root: {}", block.header.merkle);
    println!("Timestamp: {}", block.header.timestamp);
    println!("Nonce: {}", block.header.nonce);
    println!("Transactions Count: {}", block.transactions.len());

    if !block.transactions.is_empty() {
        let mut table = Table::new();
        table.add_row(row!["Sender", "Receiver", "Amount"]);
        for tx in &block.transactions {
            table.add_row(row![tx.sender, tx.receiver, tx.amount]);
        }
        table.printstd();
    } else {
        println!("{}", "No transactions".bright_black());
    }

    println!("{}", "--------------------".bright_black());
}

fn display_menu() {
    println!("\n{}", "+-----------------------------+".bright_blue());
    println!("{}", "+        MENU OPTIONS         +".bright_blue().bold());
    println!("{}", "+-----------------------------+".bright_blue());
    println!("{}", "1. Add Transaction".yellow());
    println!("{}", "2. Mine Block".yellow());
    println!("{}", "3. View Blockchain".yellow());
    println!("{}", "4. Update Difficulty".yellow());
    println!("{}", "5. Update Mining Reward".yellow());
    println!("{}", "6. Exit".yellow());
    println!("{}", "------------------------------".bright_black());
}

// --------------------
// Main CLI
// --------------------
fn main() {
    println!("{}", "+-----------------------------+".bright_blue());
    println!("{}", "+     Rust Blockchain CLI     +".bright_blue().bold());
    println!("{}", "+-----------------------------+\n".bright_blue());

    let miner = read_input("Enter miner address: ");
    let difficulty: usize = read_number("Enter difficulty (e.g., 4): ");

    let mut blockchain = Chain::new(miner.clone(), difficulty);

    loop {
        display_menu();
        let choice = read_input("Choose an option: ");

        match choice.as_str() {
            "1" => {
                println!("{}", "\n--- Add Transaction ---".cyan());
                let sender = read_input("Sender: ");
                let receiver = read_input("Receiver: ");
                let amount: f32 = read_number("Amount: ");
                blockchain.new_transaction(sender, receiver, amount);
                println!("{}", "Transaction added successfully.".green());
            }

            "2" => {
                println!("{}", "\n--- Mining Block ---".cyan());
                println!("{}", "Mining in progress...".blue());
                blockchain.mine_block();
                println!("{}", "Block mined successfully!".green());
            }

            "3" => {
                println!("{}", "\n--- Blockchain ---".cyan());
                println!("Miner: {}", miner.bright_green());
                let last_block = blockchain.chain.last().unwrap();
                println!(
                    "Difficulty: {}",
                    last_block.header.difficulty.to_string().bright_yellow()
                );
                println!(
                    "Reward: {}\n",
                    last_block.transactions[0].amount.to_string().bright_yellow()
                );

                for (i, block) in blockchain.chain.iter().enumerate() {
                    display_block(block, i);
                }
            }

            "4" => {
                let diff: usize = read_number("New difficulty: ");
                blockchain.update_difficulty(diff);
                println!("{}", format!("Difficulty updated to {}", diff).green());
            }

            "5" => {
                let reward: f32 = read_number("New reward: ");
                blockchain.update_reward(reward);
                println!("{}", format!("Mining reward updated to {}", reward).green());
            }

            "6" => {
                println!("{}", "Exiting... Goodbye!".bright_red());
                break;
            }

            _ => println!("{}", "Invalid option, try again.".red()),
        }
    }
}
