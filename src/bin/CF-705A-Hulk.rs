use std::io;

fn main() {
    let mut layer = String::new();
    io::stdin().read_line(&mut layer).expect("Error reading the input");
    
    let layer: i32 = layer.trim().parse().unwrap();

    let odd_layerstring = "I hate ";
    let even_layerstring = "I love ";

    let mut result_string = String::new();
    if layer > 1 {
    let mut count = 1;
    while count <= layer {
            if count % 2 == 0 {
                result_string += even_layerstring;
                count += 1;
            }  else {
                result_string += odd_layerstring ;
                count += 1;
            }

            if count <= layer {
                result_string += "that ";
            }
    } 
    } else {
        result_string += "I hate "
    } 

    result_string += "it";
    println!("{}", result_string);
}

/* The cleaner code is 

result = String::with_capacity(n * 12);
result.push_str("I hate");
for i in 2..n {
    if i % 2 == 0 {
    result.push_str(" that I love");
    } else {
    result.push_str(" that I hate");
    }
result.push_str(" it");
*/