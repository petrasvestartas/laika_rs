use crate::MINI_CHECK;
use crate::MINI_TEST;
use crate::REGISTER_MINI_TEST;
use crate::mini_test::TestResult;

pub fn run_exact_orientation_orient2d_across_coordinate_ranges() -> TestResult {
    MINI_TEST!("Orient2d Across Coordinate Ranges", {
        use crate::exact_orientation::orient2d;

        let below = 2.999999999999995;
        let points = [[82.0, -79.25], [below, 0.5], [3.0, 0.5]];
        let expected = (below - 3.0) * 79.75;

        MINI_CHECK!(expected < 0.0);

        for first in 0..points.len() {
            let a = points[first];
            let b = points[(first + 1) % points.len()];
            let c = points[(first + 2) % points.len()];

            MINI_CHECK!(orient2d(a[0], a[1], b[0], b[1], c[0], c[1]) == expected);
            MINI_CHECK!(orient2d(b[0], b[1], a[0], a[1], c[0], c[1]) == -expected);

            for exponent in [-1000, -450, 0, 450] {
                let scale = 2.0f64.powi(exponent);
                let x = [(a[0] + 1.0) * scale, (a[1] + 2.0) * scale];
                let y = [(b[0] + 1.0) * scale, (b[1] + 2.0) * scale];
                let z = [(c[0] + 1.0) * scale, (c[1] + 2.0) * scale];

                MINI_CHECK!(orient2d(x[0], x[1], y[0], y[1], z[0], z[1]) < 0.0);
            }
        }

        let largest = f64::MAX;
        let smallest = f64::from_bits(1);

        MINI_CHECK!(orient2d(-largest, -largest, 0.0, 0.0, largest, largest) == 0.0);
        MINI_CHECK!(orient2d(-largest, 0.0, largest, 0.0, 0.0, largest) > 0.0);
        MINI_CHECK!(orient2d(-largest, 0.0, largest, 0.0, 0.0, largest).is_infinite());
        MINI_CHECK!(orient2d(0.0, 0.0, smallest, 0.0, 0.0, smallest) == smallest);
        MINI_CHECK!(orient2d(0.0, 0.0, 2.0, 0.0, 0.0, 3.0) == 6.0);
    })
}

REGISTER_MINI_TEST!(
    "ExactOrientation",
    "Orient2d Across Coordinate Ranges",
    crate::exact_orientation_test::run_exact_orientation_orient2d_across_coordinate_ranges
);

pub fn run_exact_orientation_orient2d_near_degenerate() -> TestResult {
    MINI_TEST!("Orient2d Near Degenerate", {
        use crate::exact_orientation::orient2d;

        let step = 2.0f64.powi(-53);
        let mut exact = 0;
        let mut wrong = 0;

        for i in 0..16 {
            for j in 0..16 {
                let px = 0.5 + i as f64 * step;
                let py = 0.5 + j as f64 * step;
                let naive = (12.0 - px) * (24.0 - py) - (12.0 - py) * (24.0 - px);

                if orient2d(px, py, 12.0, 12.0, 24.0, 24.0) == 12.0 * (j - i) as f64 * step {
                    exact += 1;
                }

                if (naive > 0.0) != (j > i) || (naive < 0.0) != (j < i) {
                    wrong += 1;
                }
            }
        }

        let flipped = (-0.4 - 0.4) * (-0.3 - 0.6) - (-0.6 - 0.6) * (-0.2 - 0.4);

        MINI_CHECK!(exact == 256);
        MINI_CHECK!(wrong == 114);
        MINI_CHECK!(flipped < 0.0);
        MINI_CHECK!(orient2d(-0.4, -0.6, 0.4, 0.6, -0.2, -0.3) == 0.0);
        MINI_CHECK!(orient2d(0.4, 0.6, -0.4, -0.6, -0.2, -0.3) == 0.0);
    })
}

REGISTER_MINI_TEST!(
    "ExactOrientation",
    "Orient2d Near Degenerate",
    crate::exact_orientation_test::run_exact_orientation_orient2d_near_degenerate
);
