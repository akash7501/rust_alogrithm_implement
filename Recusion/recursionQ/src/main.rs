fn main() {
    let arr = vec![3, 1, 2];
    let mut sum_subset: Vec<i32> = Vec::new();

    find_sum_subset(&arr, 0, 0, &mut sum_subset);

    println!("{:?}", sum_subset);
}

fn find_sum_subset( arr: &[i32], idx: usize, current_sum: i32, sum_subset: &mut Vec<i32>,) {
    if idx == arr.len() {
        sum_subset.push(current_sum);
        return;
    }
    find_sum_subset(arr, idx + 1, current_sum + arr[idx], sum_subset);

    find_sum_subset(arr, idx + 1, current_sum, sum_subset);
}
