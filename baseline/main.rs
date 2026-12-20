// 对照组 A：已知语言基准（Rust），不做任何 override。
// 语言统计栏应当把本组字节计入 Rust。

struct Counter {
    value: u64,
}

impl Counter {
    fn new(start: u64) -> Self {
        Counter { value: start }
    }

    fn increment(&mut self) -> u64 {
        self.value += 1;
        self.value
    }

    fn add(&mut self, n: u64) -> u64 {
        self.value += n;
        self.value
    }

    fn value(&self) -> u64 {
        self.value
    }
}

fn sum(numbers: &[u64]) -> u64 {
    numbers.iter().fold(0u64, |acc, x| acc + x)
}

fn main() {
    let mut counter = Counter::new(10);
    for _ in 0..5 {
        counter.increment();
    }
    counter.add(20);

    let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let total = sum(&numbers);

    println!("counter = {}", counter.value());
    println!("sum     = {}", total);
}
