mod field;
mod zeta;
mod ntt;

mod tests{
    use crate::{field::FieldElement, ntt::{inv_ntt, mul_polys, ntt}, zeta::generate_zetas};

    #[test]
    fn test_generate_zetas(){
        let zetas = generate_zetas();
        assert_eq!(zetas.len(), 256);
    }

    #[test]
    fn test_round_trip_ntt(){

        let mut poly = [FieldElement::new(0); 256];
        for i in 0..256{
            poly[i] = FieldElement::new(i as i32).encode();
        }

        let mut poly_copy = poly.clone();

        ntt(&mut poly);
        inv_ntt(&mut poly);
        assert_eq!(poly, poly_copy);


    }

    #[test]
    fn test_mul_polys(){

        let mut a = [FieldElement::new(0); 256];
        a[0] = FieldElement::new(1).encode();
        a[1] = FieldElement::new(1).encode();

        let mut b = [FieldElement::new(0); 256];
        b[0] = FieldElement::new(1).encode();
        b[1] = FieldElement::new(2).encode();

        ntt(&mut a);
        ntt(&mut b);
        let result = mul_polys(&mut a, &mut b);

        assert_eq!(result[0].decode(), 1);
        assert_eq!(result[1].decode(), 3);
        assert_eq!(result[2].decode(), 2);
        assert_eq!(result[3].decode(), 0);

    }
}