use rand::Rng;

// --- 1. MATHS de base ---

/// Calcule le PGCD
fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 { let t = b; b = a % b; a = t; }
    a.abs()
}

/// Algorithme d'Euclide étendu (retourne d, u, v pour a*u + b*v = d)
fn ext_gcd(a: i64, b: i64) -> (i64, i64, i64) {
    if b == 0 { return (a, 1, 0); }
    let (d, u1, v1) = ext_gcd(b, a.rem_euclid(b));
    (d, v1, u1 - (a / b) * v1)
}

/// Inverse modulaire
fn mod_inverse(a: i64, m: i64) -> Option<i64> {
    let (d, u, _) = ext_gcd(a, m);
    if d == 1 { Some(u.rem_euclid(m)) } else { None }
}

// --- 2. MATRICES & CLEFS ---

/// Déterminant d'une matrice 3x3
fn det3x3(m: &[[i64; 3]; 3]) -> i64 {
    ( m[0][0] * (m[1][1]*m[2][2] - m[1][2]*m[2][1])
    - m[0][1] * (m[1][0]*m[2][2] - m[1][2]*m[2][0])
    + m[0][2] * (m[1][0]*m[2][1] - m[1][1]*m[2][0]) ).rem_euclid(27)
}


fn inverse_mat3x3(m: &[[i64; 3]; 3]) -> Option<[[i64; 3]; 3]> {
    let det = det3x3(m);
    let inv_det = mod_inverse(det, 27)?; 

    
    let mut inv = [[0; 3]; 3];
    inv[0][0] = ((m[1][1]*m[2][2] - m[1][2]*m[2][1]) * inv_det).rem_euclid(27);
    inv[0][1] = (-(m[0][1]*m[2][2] - m[0][2]*m[2][1]) * inv_det).rem_euclid(27);
    inv[0][2] = ((m[0][1]*m[1][2] - m[0][2]*m[1][1]) * inv_det).rem_euclid(27);
    
    inv[1][0] = (-(m[1][0]*m[2][2] - m[1][2]*m[2][0]) * inv_det).rem_euclid(27);
    inv[1][1] = ((m[0][0]*m[2][2] - m[0][2]*m[2][0]) * inv_det).rem_euclid(27);
    inv[1][2] = (-(m[0][0]*m[1][2] - m[0][2]*m[1][0]) * inv_det).rem_euclid(27);
    
    inv[2][0] = ((m[1][0]*m[2][1] - m[1][1]*m[2][0]) * inv_det).rem_euclid(27);
    inv[2][1] = (-(m[0][0]*m[2][1] - m[0][1]*m[2][0]) * inv_det).rem_euclid(27);
    inv[2][2] = ((m[0][0]*m[1][1] - m[0][1]*m[1][0]) * inv_det).rem_euclid(27);
    
    Some(inv)
}


fn gen_key() -> [[i64; 3]; 3] {
    let mut rng = rand::thread_rng();
    loop {
        let mat = [
            [rng.gen_range(0..27), rng.gen_range(0..27), rng.gen_range(0..27)],
            [rng.gen_range(0..27), rng.gen_range(0..27), rng.gen_range(0..27)],
            [rng.gen_range(0..27), rng.gen_range(0..27), rng.gen_range(0..27)],
        ];
        if gcd(det3x3(&mat), 27) == 1 { return mat; }
    }
}

// --- 3. CHIFFREMENT & DECHIFFREMENT ---

fn char_to_val(c: char) -> i64 {
    if c == ' ' { 26 } else { (c as u8 - b'A') as i64 }
}

fn val_to_char(v: i64) -> char {
    if v == 26 { ' ' } else { (v as u8 + b'A') as char }
}


fn process_hill(text: &str, mat: &[[i64; 3]; 3]) -> String {
    let mut vals: Vec<i64> = text.to_uppercase().chars().map(char_to_val).collect();
    while vals.len() % 3 != 0 { vals.push(26); }

    let mut res = String::new();
    for chunk in vals.chunks(3) {
        for i in 0..3 {
            let sum = mat[i][0]*chunk[0] + mat[i][1]*chunk[1] + mat[i][2]*chunk[2];
            res.push(val_to_char(sum % 27));
        }
    }
    res
}



fn main() {
    let key = gen_key();
    let key_inv = inverse_mat3x3(&key).unwrap();

    let msg = "HELLO MASTER RESEAU";
    let cipher = process_hill(msg, &key);
    let decrypt = process_hill(&cipher, &key_inv);

    println!("Message:   '{}'", msg);
    println!("Chiffré:   '{}'", cipher);
    println!("Déchiffré: '{}'", decrypt);
}
