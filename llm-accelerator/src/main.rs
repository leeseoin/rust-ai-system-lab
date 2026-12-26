fn kv_cache_per_token(
    num_hidden_layers: u64,
    num_key_value_heads: u64,
    head_dim: u64,
    bytes_per_value: u64, 
) -> u64 {
    // KV Cache 메모리 계산식
    num_hidden_layers * num_key_value_heads * head_dim * bytes_per_value * 2
}

fn kv_cache_multiply_tokens(
    tokens: u64,
    kv_cache_mem: u64,
) -> u64 {
    tokens * kv_cache_mem
}

fn bytes_to_mib(
    bytes: u64,
) -> f64 {
    bytes as f64 / 1_048_576.0
}

fn model_bytes(
    parameter_count: u64,
    bytes_per_parameter: u64,
) -> u64 {
    parameter_count * bytes_per_parameter
}



fn main() {

    let parameter_count: u64 = 8_190_735_360;
    let bytes_per_parameter: u64 = 2;
    let bytes_per_value: u64 = 2;
    
    let weights_bytes = model_bytes(
        parameter_count,
        bytes_per_parameter
    );
    let weights_gb = weights_bytes as f64 / 1_000_000_000.0;

    let num_hidden_layers: u64 = 36;
    let num_attention_heads: u64 = 32;
    let num_key_value_heads: u64 = 8;
    let head_dim: u64 = 128;

    let kv_cache_mem = kv_cache_per_token(
        num_hidden_layers,
        num_key_value_heads,
        head_dim,
        bytes_per_parameter,
    );

    println!("5단계최종 gib = {weights_gb:.2}GB");

    let token_lengths: [u64; 4] = [512, 2048, 4096, 8192];
    
    for tokens in token_lengths {
        let kv_cache_tokens = kv_cache_multiply_tokens(
        tokens,
        kv_cache_mem,
    );
    let kv_mib = bytes_to_mib(kv_cache_tokens);
    // let kv_mib = kv_cache_tokens as f64 / 1_048_576.0;
        println!("{tokens} tokens = {kv_mib} MiB");
        println!("{kv_cache_tokens} bytes");
    }
    

    // println!({tokens} tokens = kv_cache_mem);
    println!("Model weights = {}", weights_bytes); 
    println!("Hidden Layers = {}", num_hidden_layers); 
    println!("Attention Heads = {}", num_attention_heads); 
    println!("KV Heads = {}", num_key_value_heads); 
    println!("Head Dimension = {}", head_dim);
    println!("KV Cache 메모리 값 = {}", kv_cache_mem);
}

#[test]
fn kv_cache_sizes() {
    let kv = kv_cache_per_token(36, 8, 128, 2);

    assert_eq!(kv_cache_multiply_tokens(0, kv), 0);
    assert_eq!(kv_cache_multiply_tokens(1, kv), 147_456);
    assert_eq!(kv_cache_multiply_tokens(8192, kv), 1_207_959_552);
    assert_eq!(model_bytes(8_190_735_360, 2), 16_381_470_720);
}