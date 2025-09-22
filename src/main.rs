fn main() {
    // Break keyword exits a loop
    let mut count = 0;
    loop {
        count = count + 1;
        println!("{count}");
        if count >= 3 {
            break;
        }
    }

    // Value after break is returned, this is HUGE
    let mut count = 0;
    let result = loop {
        count += 1;

        if count == 10 {
            break count * 2;
        }
    };
    println!("{result} equals 20");

    // Loop labels specify which loop the
    // break/continue is referring to using '
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");

    // while builds conditional into loop
    let mut count = 3;
    while count != 0 {
        println!("{count}!");
        count -= 1;
    }
    println!("Liftoff!");

    // While loop over array
    let a = [10, 20, 30, 40, 50];
    let mut index = 0;
    while index < 5 {
        println!("the value is: {}", a[index]);
        index += 1;
    }

    // For loop over array
    // This is safer as there is no index
    for element in a {
        println!("the value is: {element}");
    }

    // Ranged for loop
    // .rev reverses the range i.e abc cba
    for n in (1..4).rev() {
        println!("{n}!");
    }
    println!("Liftoff!");
}
