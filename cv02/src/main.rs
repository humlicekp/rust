mod random_number;
mod qes;

fn main() {

    // random_number::guess_random_number();

    let (a,b,c) = (2.0, 3.0 , 1.0);

    match qes::solve_quadratic(a, b, c){
        qes::Roots::One(root) => println!("The equation has one root: {}", root),
        qes::Roots::Two(root1, root2) => println!("The equation has two roots: {} and {}", root1, root2),
        qes::Roots::Complex => println!("The equation has complex roots."),
    }
}
