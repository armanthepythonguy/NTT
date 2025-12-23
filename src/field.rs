// The ML-DSA modulus
pub const Q: i32 = 8_380_417;
// 2^32 % Q
pub const MONT_R: i32 = 4_186_625;
// Q^-1 mod 2^32 (Magic constant for Montgomery)
pub const QINV: i32 = 58_728_449;

pub const ROOT_OF_UNITY: i64 = 1753;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldElement(pub i32);

impl FieldElement {

    pub const fn new(val: i32) -> Self {

        if val >= Q {
            FieldElement(val - Q)
        } else if val < 0 {
            FieldElement(val + Q)
        } else {
            FieldElement(val)
        }
    }

    pub fn add(self, other: Self) -> Self{

        let res = self.0 + other.0;
        if(res>=Q){
            FieldElement(res-Q)
        }else{
            FieldElement(res)
        }
        
    }

    pub fn sub(self, other:Self) -> Self{

        let res = self.0 - other.0;
        if(res<0){
            FieldElement(res+Q)
        }else{
            FieldElement(res)
        }
    }

    pub fn montgomery_reduce(a: i64) -> i32 {
        let t = (a as i32).wrapping_mul(QINV);
        let t = (t as i64).wrapping_mul(Q as i64);
        let res = ((a - t) >> 32) as i32;
        
        if res < 0 {
            res + Q
        } else {
            res
        }
    }

    pub fn mul(self, other:Self) -> Self{

        let product = (self.0 as i64).wrapping_mul(other.0 as i64);
        FieldElement(Self::montgomery_reduce(product))
    }

    pub fn encode(self) -> Self{
        let val = (self.0 as i64 * MONT_R as i64) % Q as i64;
        FieldElement(val as i32)
    }

    pub fn decode(self) -> i32{
        Self::montgomery_reduce(self.0 as i64)
    }
    
}