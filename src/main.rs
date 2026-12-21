mod vec3;
use vec3::Vec3;

fn main() {
    println!("Hello, world!");
}


#[cfg(test)]
mod test {
    
    #[test]
   fn generates_a_vector(){

       let vec1 = Vec3(1.0, 2.0, 3.0);
       println!("{}", vec1);
   
   }
}
