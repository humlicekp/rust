//

// this enum represents the possible types of roots for a quadratic equation
// The syntax works as follows: <EnumName>::<VariantName>(<data>)

pub enum Roots {
    One(f64),
    Two(f64, f64),
    Complex,
}

pub fn solve_quadratic(a:f32, b:f32, c:f32) -> Roots {
    
    let d :f32 = b*b - 4.0*a*c;

    if d > 0.0 {
        let root1 = (-b + d.sqrt()) / (2.0 * a);
        let root2 = (-b - d.sqrt()) / (2.0 * a);
        Roots::Two(root1 as f64, root2 as f64)
    } else if d == 0.0 {
        let root = -b / (2.0 * a);
        Roots::One(root as f64)
    } else {
        Roots::Complex
    }



}