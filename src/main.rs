use std::collections::HashMap;
use std::io;

#[derive(Debug, PartialEq)]
enum Category {
    Food,
    Transport,
    Entertainment,
    Utilities,
    Other,
}
#[derive(Debug)]
struct Expense {
    amount: f64,
    description: String,
    id: u64,
    category: Category,
}
fn main() {
    greet();
    let mut loop_variable: bool = true;
    let mut expenses: HashMap<u64, Expense> = HashMap::new();

    // --- TEST DATA SEEDING — remove before shipping ---
let test_expenses = vec![
    Expense { id: 1, amount: 45.99, description: "Groceries at Walmart".to_string(), category: Category::Food },
    Expense { id: 2, amount: 12.50, description: "Uber to work".to_string(), category: Category::Transport },
    Expense { id: 3, amount: 89.00, description: "Netflix + Spotify bundle".to_string(), category: Category::Entertainment },
    Expense { id: 4, amount: 150.00, description: "Electricity bill".to_string(), category: Category::Utilities },
    Expense { id: 5, amount: 23.75, description: "Coffee with friend".to_string(), category: Category::Food },
    Expense { id: 6, amount: 340.00, description: "Flight ticket".to_string(), category: Category::Transport },
    Expense { id: 7, amount: 60.00, description: "Concert ticket".to_string(), category: Category::Entertainment },
    Expense { id: 8, amount: 75.20, description: "Water bill".to_string(), category: Category::Utilities },
    Expense { id: 9, amount: 15.00, description: "Random gift for a friend".to_string(), category: Category::Other },
    Expense { id: 10, amount: 200.00, description: "New phone case + accessories".to_string(), category: Category::Other },
];

for expense in test_expenses {
    expenses.insert(expense.id, expense);
}
// --- END TEST DATA SEEDING ---

    while loop_variable {
        print!(
            "\n MENU
        🧾 Create A New Expense -----------------  1
        ➕ Update An Expense --------------------- 2
        💰 Get Total Expense --------------------- 3
        📋 List Expense(s) ----------------------- 4
        🪙  Get Total Expenses for a Category ------5
        💥 Quit program -------------------------- 0
    "
        );
        let input_number: u64 = get_input();
        match input_number {
            1 => {
                println!("Creating your Expense....");
                let expenses_len = expenses.len();
                let expense: Expense = create_expense(expenses_len as u64);
                let key: &u64 = &expense.id;
                println!("Your Expense was created Successfully! \n  {:#?}", &expense);
                expenses.entry(*key).or_insert(expense);
            }
            2 => loop {
                println!("What is the ID of the Expense you want to Update? (0 to cancel): ");
                let _id = get_input();
                if _id == 0 {
                    break;
                }
                match expenses.remove(&_id) {
                    Some(expense) => {
                        let new_expense = update_expense(expense);
                        println!("Expense Updated Successfully: \n {:#?}", &new_expense);
                        expenses.insert(_id, new_expense);
                        break;
                    }
                    None => {
                        println!("No expense with that ID exists. Try again.");
                    }
                }
            },
            3 => {
                let total: f64 = get_total_expense(&expenses);
                println!("The Total Amount in your Expenses is {}",total);
            }
            4 => {
                println!(
                    "What is the ID of the Expense you want to see? (If no Id is provided all expenses will be returned): "
                );
                // let _id = get_input();
                loop {
                    let mut input = String::new();
                    io::stdin()
                        .read_line(&mut input)
                        .expect("Failed to read line");
                    match &input.trim().parse::<u64>() {
                        Ok(key) => match expenses.get(key) {
                            Some(expense) => {
                                println!("{:#?}", expense);
                                break;
                            }
                            None => {
                                println!("That is not a valid ID, Please enter a valid ID");
                                continue;
                            }
                        },
                        Err(_) => {
                            for v in expenses.values() {
                                println!("{:#?}", v);
                            }
                            break;
                        }
                    }
                }
            }
            5 => {
                let user_category: Category;
                loop {
                    println!("Which Category do you want to get the Total Expense?: ");
                    let mut input_category = String::new();
                    io::stdin()
                        .read_line(&mut input_category)
                        .expect("Failed to read Category!");

                    user_category = match input_category.trim() {
                        "Food" => Category::Food,
                        "Transport" => Category::Transport,
                        "Entertainment" => Category::Entertainment,
                        "Utilities" => Category::Utilities,
                        "Other" => Category::Other,
                        _ => {
                            println!("That is not a valid Category, Please Try Again!");
                            continue;
                        }
                    };
                    break;
                }

                let total = get_total_expense_per_category(&expenses, user_category);
                println!("The Total Expense for this Category is {total}");
            }
            0 => loop_variable = false,
            _ => {
                println!("That is not a valid request")
            }
        }
    }
}
fn greet() {
    println!("✅✅✅Hello, This is an Expense Tracker App✅✅✅");
}
fn get_input() -> u64 {
    let number: u64 = loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        match input.trim().parse() {
            Ok(n) => break n,
            Err(_) => println!("Not a valid input Please Try Again!"),
        }
    };
    number
}
fn create_expense(id: u64) -> Expense {
    loop {
        let mut amount_input = String::new();
        println!("Enter the Amount for this Expense: ");
        io::stdin()
            .read_line(&mut amount_input)
            .expect("Failed to read Amount");
        let amount: f64 = match amount_input.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Invalid Amount, please try again");
                continue;
            }
        };
        let mut description = String::new();
        println!("Enter the description for this Expense: ");
        io::stdin()
            .read_line(&mut description)
            .expect("Failed to read line");
        let description = description.trim().to_string();

        let mut category = String::new();
        println!(
            "Enter the Category of Expense (Food, Transport, Entertainment, Utilities and Others): "
        );
        io::stdin()
            .read_line(&mut category)
            .expect("Failed to read line");
        let category = match category.trim() {
            "Food" => Category::Food,
            "Transport" => Category::Transport,
            "Entertainment" => Category::Entertainment,
            "Utilities" => Category::Utilities,
            "Other" => Category::Other,
            _ => {
                println!("That is not a valid category");
                continue;
            }
        };
        return Expense {
            amount,
            description,
            category,
            id: { id + 1 },
        };
    }
}
fn update_expense(expense: Expense) -> Expense {
    println!("The Expense you want to update {:#?}", &expense);
    let mut description = expense.description;
    let mut category = expense.category;
    loop {
        println!(
            "Do you want to update the Amount? (Input the update for the amount, any other value except a number will not be updated): "
        );
        let mut input_amount = String::new();
        io::stdin()
            .read_line(&mut input_amount)
            .expect("Failed to read line!");
        let amount = match input_amount.trim().parse() {
            Ok(amt) => amt,
            Err(_) => {
                println!("No Update done to the amount");
                continue;
            }
        };
        println!(
            "Do you want to update the description ? (If space is blank, nothing will be updated)"
        );
        let mut input_description = String::new();
        io::stdin()
            .read_line(&mut input_description)
            .expect("Failed to read the description");
        let input_description = input_description.trim();
        if !input_description.is_empty() {
            description = input_description.to_string();
        }

        println!(
            "Do you want to update the category ? (If space is blank, nothing will be updated)"
        );
        let mut input_category = String::new();
        io::stdin()
            .read_line(&mut input_category)
            .expect("Failed to read description");
        let input_category = input_category.trim();
        if !input_category.is_empty(){
            category = match input_category {
                "Food" => Category::Food,
                "Transport" => Category::Transport,
                "Entertainment" => Category::Entertainment,
                "Utilities" => Category::Utilities,
                "Other" => Category::Other,
                _ => {
                    println!("That is not a valid category");
                    continue;
                }
            };
        }
        return Expense {
            amount,
            description,
            id: expense.id,
            category,
        };
    }
}
fn get_total_expense_per_category(map: &HashMap<u64, Expense>, input_category: Category) -> f64 {
    map.values()
        .filter(|v| v.category == input_category)
        .map(|v| v.amount)
        .sum()
}
fn get_total_expense(map: &HashMap<u64, Expense>) -> f64 {
    map.values().map(|v| v.amount).sum()
}
