#[cfg(test)]
mod tests {
    use crate::price::{
        compute_price, compute_ticket_price, Format, Gender, MovieInfo, RatingRestriction,
        TicketError, TicketInput,
    };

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

    // 年齢制限関連のテスト
    #[test]
    fn test_g_rated_movie_all_ages() {
        let movie = MovieInfo {
            title: "子ども向けアニメ".to_string(),
            rating: RatingRestriction::G,
        };

        let child_input = TicketInput {
            age: 8,
            gender: Gender::Female,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };

        let result = compute_ticket_price(&child_input, &movie);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1000); // 小人料金
    }

    #[test]
    fn test_r15_movie_allowed() {
        let movie = MovieInfo {
            title: "アクション映画".to_string(),
            rating: RatingRestriction::R15,
        };

        let adult_input = TicketInput {
            age: 20,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };

        let result = compute_ticket_price(&adult_input, &movie);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1500); // 大学生料金
    }

    #[test]
    fn test_r15_movie_denied() {
        let movie = MovieInfo {
            title: "アクション映画".to_string(),
            rating: RatingRestriction::R15,
        };

        let child_input = TicketInput {
            age: 12,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };

        let result = compute_ticket_price(&child_input, &movie);
        assert!(result.is_err());
        match result.unwrap_err() {
            TicketError::AgeRestricted {
                required_age,
                customer_age,
                movie_title,
            } => {
                assert_eq!(required_age, 15);
                assert_eq!(customer_age, 12);
                assert_eq!(movie_title, "アクション映画");
            }
            _ => panic!("Expected AgeRestricted error"),
        }
    }

    #[test]
    fn test_r18_movie_denied() {
        let movie = MovieInfo {
            title: "ホラー映画".to_string(),
            rating: RatingRestriction::R18,
        };

        let minor_input = TicketInput {
            age: 17,
            gender: Gender::Female,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };

        let result = compute_ticket_price(&minor_input, &movie);
        assert!(result.is_err());
        match result.unwrap_err() {
            TicketError::AgeRestricted {
                required_age,
                customer_age,
                ..
            } => {
                assert_eq!(required_age, 18);
                assert_eq!(customer_age, 17);
            }
            _ => panic!("Expected AgeRestricted error"),
        }
    }

    #[test]
    fn test_pg12_movie_boundary() {
        let movie = MovieInfo {
            title: "ファミリー映画".to_string(),
            rating: RatingRestriction::PG12,
        };

        // 12歳ちょうど - 許可される
        let exactly_12_input = TicketInput {
            age: 12,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };

        let result = compute_ticket_price(&exactly_12_input, &movie);
        assert!(result.is_ok());

        // 11歳 - 制限される（保護者同伴が望ましいが、システム上は制限）
        let under_12_input = TicketInput {
            age: 11,
            gender: Gender::Female,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };

        let result = compute_ticket_price(&under_12_input, &movie);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_age_input() {
        let movie = MovieInfo {
            title: "普通の映画".to_string(),
            rating: RatingRestriction::G,
        };

        let invalid_input = TicketInput {
            age: 150, // 不正な年齢
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::Standard,
        };

        let result = compute_ticket_price(&invalid_input, &movie);
        assert!(result.is_err());
        match result.unwrap_err() {
            TicketError::InvalidInput(msg) => {
                assert!(msg.contains("年齢が範囲外"));
            }
            _ => panic!("Expected InvalidInput error"),
        }
    }

    #[test]
    fn test_r15_with_discount_and_format() {
        let movie = MovieInfo {
            title: "大人向け3D映画".to_string(),
            rating: RatingRestriction::R15,
        };

        // シニア + 3D
        let senior_input = TicketInput {
            age: 65,
            gender: Gender::Male,
            is_wednesday: false,
            couple: false,
            format: Format::ThreeD,
        };

        let result = compute_ticket_price(&senior_input, &movie);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1100 + 400); // シルバー割 + 3D料金
    }
}
