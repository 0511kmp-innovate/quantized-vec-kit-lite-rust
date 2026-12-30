use quantized_vec_kit_lite::stage3_orchestrator::run_full_pipeline;
fn main() { println!("{:?}", run_full_pipeline().unwrap().primary_metric); }
