fn factorial(x: i32, dp: &mut Vec<i32>) -> i32 {
    if dp[x as usize] != -1 {
        return dp[x as usize];
    }

    if x <= 0 {
        return 1;
    }

    dp[x as usize] = x * factorial(x - 1, dp);
    dp[x as usize]
}
fn combine(cmb_arr: &mut Vec<Vec<i32>>, temp_arr: &mut Vec<i32>, st: i32, n: i32, k: i32, cnt: i32) {

    if cnt == k {
        cmb_arr.push(temp_arr.clone());
        return
    }

    for xr in st..=n {
        temp_arr.push(xr);
        combine(cmb_arr, temp_arr, xr + 1, n, k, cnt + 1);
        temp_arr.pop();
    }

}

fn main() {
    let n: i32 = 1;
    let k: i32 = 1;

    let mut dp: Vec<i32> = vec![-1; n as usize + 1];
    dp[1] = 1;

    let pos_cmb: i32 = factorial(n, &mut dp) / (factorial(k, &mut dp) * factorial(n - k, &mut dp));
    let mut cmb_arr: Vec<Vec<i32>> = Vec::with_capacity(pos_cmb as usize + 1);
    let mut temp_arr: Vec<i32> = Vec::with_capacity(k as usize);

    combine(&mut cmb_arr, &mut temp_arr, 1, n, k, 0);

    println!("{:?}", cmb_arr);
}
