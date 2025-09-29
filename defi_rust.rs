fn main() {
    println!("Hello, DeFi world!");
    let deposit: f64 = 100.0;
    let interest_rate: f64 = 0.08;
    let interest = deposit * interest_rate;
    println!("Deposited {:.2} tokens, earned {:.2} as interest", deposit, interest);
}
