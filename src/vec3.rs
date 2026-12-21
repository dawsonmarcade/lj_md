use std::ops::AddAssign;


#[derive(Debug, Clone, Copy, PartialEq)]

pub struct Vec3 {
   pub x: f64, 
   pub y: f64,
   pub z: f64,
}

impl Vec3 {
    
    fn add(&self, other: &Vec3) -> Self {
      
        Self { 
          x :  self.x + other.x,
          y : self.y + other.y,
          z :  self.z + other.z,
      }

    }
    fn sub(&self, other: &Vec3)-> Self {
        
        Self{
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
    fn neg(&self) -> Self{
        Self{
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
    fn mul(&self, point: f64) -> Self {
        Self {
            x: self.x * point,
            y: self.y * point,
            z: self.z * point,

        }
    

    
    }
}   

impl AddAssign for Vec3 {
   
    fn add_assign(&mut self, rhs: Self) {
        self += 1
    }
}
