#[cfg(test)]
mod tests {
    use crate::price::{compute_price, Format, Gender, TicketInput};

    #[test]
    fn test_adult_standard_price() {
        let input = TicketInput {
            age: 25,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };
        assert_eq!(compute_price(&input), 1800);
    }

    #[test]
    fn test_child_price() {
        let input = TicketInput {
            age: 10,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };
        assert_eq!(compute_price(&input), 1000);
    }

    #[test]
    fn test_high_school_price() {
        let input = TicketInput {
            age: 17,
            gender: Gender::Female,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };
        assert_eq!(compute_price(&input), 1200);
    }

    #[test]
    fn test_university_price() {
        let input = TicketInput {
            age: 20,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };
        assert_eq!(compute_price(&input), 1500);
    }

    #[test]
    fn test_senior_discount() {
        let input = TicketInput {
            age: 65,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };
        assert_eq!(compute_price(&input), 1100);
    }

    #[test]
    fn test_ladies_day_discount() {
        let input = TicketInput {
            age: 25,
            gender: Gender::Female,
            is_wednesday: true,
            couple: false,
            format: Format::Standard,
        };
        assert_eq!(compute_price(&input), 1200);
    }

    #[test]
    fn test_couple_discount() {
        let input = TicketInput {
            age: 25,
            gender: Gender::Male,
            is_wednesday: false,
            couple: true,
            format: Format::Standard,
        };
        assert_eq!(compute_price(&input), 2400);
    }

    #[test]
    fn test_3d_format_charge() {
        let input = TicketInput {
            age: 25,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::ThreeD,
        };
        assert_eq!(compute_price(&input), 1800 + 400);
    }

    #[test]
    fn test_4d_format_charge() {
        let input = TicketInput {
            age: 25,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::FourD,
        };
        assert_eq!(compute_price(&input), 1800 + 1000);
    }

    #[test]
    fn test_senior_with_3d() {
        let input = TicketInput {
            age: 65,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::ThreeD,
        };
        assert_eq!(compute_price(&input), 1100 + 400);
    }

    #[test]
    fn test_couple_with_4d() {
        let input = TicketInput {
            age: 25,
            gender: Gender::Male,
            is_wednesday: false,
            couple: true,
            format: Format::FourD,
        };
        assert_eq!(compute_price(&input), 2400 + 1000);
    }

    #[test]
    fn test_senior_couple_precedence() {
        // シニアとカップルの両方に該当する場合、カップル割が優先される
        let input = TicketInput {
            age: 65,
            gender: Gender::Male,
            is_wednesday: false,
            couple: true,
            format: Format::Standard,
        };
        assert_eq!(compute_price(&input), 2400);
    }

    #[test]
    fn test_all_prices_non_negative() {
        let test_cases = vec![
            (10, Gender::Male, false, false, Format::Standard),
            (17, Gender::Female, true, false, Format::ThreeD),
            (20, Gender::Male, false, false, Format::FourD),
            (25, Gender::Female, true, false, Format::Standard),
            (65, Gender::Male, false, false, Format::Standard),
            (25, Gender::Male, false, true, Format::FourD),
        ];

        for (age, gender, is_wednesday, couple, format) in test_cases {
            let input = TicketInput {
                age,
                gender,
                is_wednesday,
                couple,
                format,
            };
            let price = compute_price(&input);
            // u32は常に非負だが、仕様として明示的に確認
            #[allow(clippy::absurd_extreme_comparisons)]
            {
                assert!(
                    price >= 0,
                    "Price should be non-negative for input: {:?}",
                    input
                );
            }
        }
    }
}
