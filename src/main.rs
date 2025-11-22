// Prime Factorization

// Break down any number into its prime factors
// Return them in ascending order with their powers
// Handle edge cases (1, 0, negatives)

fn main() {
    println!("Prime Factorization!");

    println!("Please enter a number");

    let mut input1 = String::new();
    std::io::stdin()
        .read_line(&mut input1)
        .expect("Failed to read line");

    let input_number = input1.trim().parse::<u32>().unwrap_or(0);

    let factors_of_number = get_factors(input_number);

    println!(
        "The factors of {} are {:?}",
        input_number, factors_of_number
    );

    let mut prime_factors: Vec<u32> = Vec::new();
    let mut final_factorization: Vec<u32> = Vec::new();

    for num in factors_of_number {
        if is_prime(num) {
            prime_factors.push(num);
        }
    }

    println!(
        "The prime factors of {} are {:?}",
        input_number, prime_factors
    );
    for &num in &prime_factors {
        // note the & and the pattern &
        if is_prime(num) {
            final_factorization.push(num);
        }

        let mut remaining = input_number;

        for &num in &prime_factors {
            while remaining % num == 0 {
                final_factorization.push(num);
                remaining /= num;
            }
        }
    }

    println!("The factorization values are {:?}", final_factorization);

    // for (index, num) in factors_of_number.iter().enumerate() {
    //     println!("Index: {}, Value: {}", index, num);
    // }

    // for i in 1..input_number{

    //       if is_prime(i) {
    //     prime_factors.push(i);
    // }
}

fn is_prime(n: u32) -> bool {
    if n <= 1 {
        return false; // 0 and 1 are not prime
    }
    if n == 2 {
        return true; // 2 is prime
    }
    if n % 2 == 0 {
        return false; // even numbers > 2 are not prime
    }

    let sqrt_n = (n as f64).sqrt() as u32;

    for i in (3..=sqrt_n).step_by(2) {
        if n % i == 0 {
            return false; // divisible by i → not prime
        }
    }

    true // no divisors found → prime
}

fn get_factors(n: u32) -> Vec<u32> {
    let mut factors = Vec::new();

    for i in 1..=n {
        if n % i == 0 {
            factors.push(i);
        }
    }

    factors
}
