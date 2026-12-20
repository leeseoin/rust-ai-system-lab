fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    
}

fn main() {
    let query: Vec<f32> = vec![1.0, 0.0, 0.0];
    let apple: Vec<f32> = vec![1.0, 0.0, 0.0];
    let rust: Vec<f32> = vec![0.0, 1.0, 0.0];
    let cuda: Vec<f32> = vec![0.0, 0.0, 1.0];


    let apple_score = dot_product(&query, &apple);
    println!("Apple 로봇 연구 = {apple_score}")
}