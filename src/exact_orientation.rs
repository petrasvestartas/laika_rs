/// A finite double as mantissa times two to the shift, with its sign.
struct Coordinate {
    mantissa: u64,  // Significand with the hidden bit.
    shift: i32,     // Binary exponent above the smallest subnormal.
    negative: bool, // True below zero.
}

/// Split a finite double into mantissa, shift and sign.
fn coordinate(value: f64) -> Coordinate {
    let bits = value.to_bits();
    let exponent = ((bits >> 52) & 2047) as i32;

    if exponent == 2047 {
        panic!("Exact orientation requires finite coordinates");
    }

    let fraction = bits & ((1u64 << 52) - 1);

    if exponent != 0 {
        Coordinate {
            mantissa: fraction | (1u64 << 52),
            shift: exponent - 1,
            negative: (bits >> 63) != 0,
        }
    } else {
        Coordinate {
            mantissa: fraction,
            shift: 0,
            negative: (bits >> 63) != 0,
        }
    }
}

/// Add word at index, carrying upward.
fn add_word(value: &mut [u64; 67], index: usize, word: u64) {
    let mut index = index;
    let mut word = word;

    while word != 0 {
        if index == value.len() {
            panic!("Exact orientation integer capacity exceeded");
        }

        let (sum, carry) = value[index].overflowing_add(word);
        value[index] = sum;
        word = carry as u64;
        index += 1;
    }
}

/// Add word shifted left by shift bits.
fn add_shifted(value: &mut [u64; 67], word: u64, shift: i32) {
    let index = (shift / 64) as usize;
    let offset = shift % 64;
    add_word(value, index, word << offset);

    if offset != 0 {
        add_word(value, index + 1, word >> (64 - offset));
    }
}

/// Add the exact product a * b to positive or negative, its sign flipped when subtract.
fn product(positive: &mut [u64; 67], negative: &mut [u64; 67], a: f64, b: f64, subtract: bool) {
    let first = coordinate(a);
    let second = coordinate(b);
    let result = if (first.negative != second.negative) != subtract {
        negative
    } else {
        positive
    };
    let a0 = first.mantissa & 0xffffffff;
    let a1 = first.mantissa >> 32;
    let b0 = second.mantissa & 0xffffffff;
    let b1 = second.mantissa >> 32;
    let shift = first.shift + second.shift;
    add_shifted(result, a0 * b0, shift);
    add_shifted(result, a0 * b1, shift + 32);
    add_shifted(result, a1 * b0, shift + 32);
    add_shifted(result, a1 * b1, shift + 64);
}

/// Three-way comparison of two wide integers.
fn compare(first: &[u64; 67], second: &[u64; 67]) -> i32 {
    for i in (0..first.len()).rev() {
        if first[i] != second[i] {
            if first[i] > second[i] {
                return 1;
            }

            return -1;
        }
    }

    0
}

/// First minus second for first not below second.
fn difference(first: &[u64; 67], second: &[u64; 67]) -> [u64; 67] {
    let mut result = [0u64; 67];
    let mut borrow = 0u64;

    for i in 0..result.len() {
        let part = first[i].wrapping_sub(second[i]);
        result[i] = part.wrapping_sub(borrow);
        borrow = ((first[i] < second[i]) || (part < borrow)) as u64;
    }

    result
}

/// Bit at index.
fn bit(value: &[u64; 67], index: i32) -> bool {
    ((value[(index / 64) as usize] >> (index % 64)) & 1) != 0
}

/// True when any of the lowest count bits is set.
fn below(value: &[u64; 67], count: i32) -> bool {
    let words = (count / 64) as usize;

    for word in &value[..words] {
        if *word != 0 {
            return true;
        }
    }

    let remainder = count % 64;

    remainder != 0 && (value[words] & ((1u64 << remainder) - 1)) != 0
}

/// Value times two to the exponent, exact while the result is representable.
fn ldexp(value: f64, exponent: i32) -> f64 {
    let mut result = value;
    let mut exponent = exponent;

    while exponent > 1023 {
        result *= f64::from_bits(2046u64 << 52);
        exponent -= 1023;
    }

    while exponent < -1022 {
        result *= f64::from_bits(1u64 << 52);
        exponent += 1022;
    }

    result * f64::from_bits(((exponent + 1023) as u64) << 52)
}

/// The wide integer scaled by two to the -2148, rounded to nearest even, never rounded to zero.
fn magnitude(value: &[u64; 67]) -> f64 {
    let mut high = value.len();

    while high != 0 && value[high - 1] == 0 {
        high -= 1;
    }

    if high == 0 {
        return 0.0;
    }

    let bits = ((high - 1) * 64) as i32 + 64 - value[high - 1].leading_zeros() as i32;
    let shift = if bits > 1127 { bits - 53 } else { 1074 };
    let index = (shift / 64) as usize;
    let offset = shift % 64;
    let mut leading = value[index] >> offset;

    if offset != 0 && index + 1 < value.len() {
        leading |= value[index + 1] << (64 - offset);
    }

    leading &= (1u64 << 53) - 1;

    if shift != 0 && bit(value, shift - 1) && (below(value, shift - 1) || (leading & 1) != 0) {
        leading += 1;
    }

    let result = ldexp(leading as f64, shift - 2148);

    if result == 0.0 {
        return f64::from_bits(1);
    }

    result
}

/// Determinant of a, b, c in wide integers, rounded once.
fn exact(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64) -> f64 {
    let mut positive = [0u64; 67];
    let mut negative = [0u64; 67];
    product(&mut positive, &mut negative, bx, cy, false);
    product(&mut positive, &mut negative, by, ax, false);
    product(&mut positive, &mut negative, ay, cx, false);
    product(&mut positive, &mut negative, bx, ay, true);
    product(&mut positive, &mut negative, ax, cy, true);
    product(&mut positive, &mut negative, by, cx, true);
    let sign = compare(&positive, &negative);

    if sign == 0 {
        return 0.0;
    }

    if sign > 0 {
        return magnitude(&difference(&positive, &negative));
    }

    -magnitude(&difference(&negative, &positive))
}

/// Twice the signed area of a, b, c with an exact sign: a float filter, else the exact determinant.
pub fn orient2d(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64) -> f64 {
    let left = (bx - ax) * (cy - ay);
    let right = (by - ay) * (cx - ax);
    let determinant = left - right;
    let sum = left.abs() + right.abs();
    let epsilon = f64::EPSILON;

    if determinant.is_finite()
        && sum.is_finite()
        && sum >= f64::MIN_POSITIVE / epsilon
        && determinant.abs() > (8.0 * epsilon) * sum
    {
        return determinant;
    }

    exact(ax, ay, bx, by, cx, cy)
}
