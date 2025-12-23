use crate::{field::FieldElement, zeta::{INVERSE_N, ZETAS}};

pub fn ntt(a: &mut [FieldElement; 256]) {

    let mut k=1;
    let mut len = 128;

    while len >= 1{

        for start in (0..256).step_by(2*len){
            let zeta = FieldElement::new(ZETAS[k]);
            k += 1;

            for j in start..start+len{
                let t = a[j+len].mul(zeta);
                let aj = a[j];

                a[j+len] = aj.sub(t);
                a[j] = aj.add(t);
            }
        }
        len >>= 1;
    }
    
}

pub fn mul_polys(a: &mut [FieldElement; 256], b: &mut [FieldElement; 256]) -> [FieldElement; 256] {


    let mut result = [FieldElement::new(0); 256];

    for i in 0..256{
        result[i] = a[i].mul(b[i]);
    }

    inv_ntt(&mut result);
    result
}

pub fn inv_ntt(a: &mut [FieldElement; 256]) {


    let mut k = 255;
    let mut len = 1;

    while len < 256{

        for start in (0..256).step_by(2*len){
            let zeta = FieldElement::new(0).sub(FieldElement::new(ZETAS[k]));
            k -= 1;

            for j in start..start+len{
                let t = a[j];
                a[j] = t.add(a[j+len]);
                a[j+len] = t.sub(a[j+len]).mul(zeta);
            }
        }
        len <<= 1;
    }

    for i in 0..256{
        a[i] = a[i].mul(INVERSE_N);
    }
}