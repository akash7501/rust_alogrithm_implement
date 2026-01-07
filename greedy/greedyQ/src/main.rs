
fn main() {
    let g = vec![10,9,8,7];
    let s = vec![5,6,7,8];
    let la = vec![5,5,5,10,20];
    let result = find_content_children(&g, &s);
    println!("Result: {}", result);
    let  res = lemode_change_problem(&la);
        println!("Result: {}", res);
        //sjf
        let sjfa = vec![0,0,7,1,2];
       let sj =  sjf(&sjfa);

       //jump game
       let jpa = vec! [3,2,1,1,4];
       let jumpres = can_jump(&jpa);
      let min_j= find_min(&jpa);
       print!("{}",min_j)


}

fn find_content_children(g: &Vec<i32>, s: &Vec<i32>) -> i32 {
    
    let gs = g.len();
    let ss = s.len();
    let mut g= g.clone();
    let mut s = s.clone();

    g.sort();
    s.sort();

    let mut l=0;
    let mut r  =0;
    while l<ss && r<gs {
        if g[r]<=s[l]{
            r+=1;
        }
        l+=1;
    }
  r as i32
}

fn lemode_change_problem(ls:&Vec<i32>)->bool{
    let mut five =0;
    let mut ten =0;
    let mut tty=0;
    for i in ls {
        match i {
            5 => {five+=1;}
            10=> {
                if five == 0{
                    return false;
                }
                five-=1;
                ten+=1;
            }
            20=> {
                if ten > 0 && five >0 {
                    ten-=1;
                    five-=1;
                    tty+=1;
                }
                else if  five >=3  {
                    five -=3;
                    
                }
                else {
                    return false;
                }
            }

            _=> return  false
        }

    }
true
}

fn sjf(sjf:&Vec<i32>)->i32 {
    let  mut sjf_sort = sjf.clone();
    sjf_sort.sort();
    let mut t=0;
    let mut wt =0;


    return 5 as i32
}

fn can_jump(jp: &[i32]) -> bool {
    let mut max_reach: usize = 0;
    for i in 0..jp.len() {
        if i > max_reach {
            return false;
        }

        let jump = jp[i] as usize;
        max_reach = max_reach.max(i + jump);
    }

    true
}


// fn min_jump(jp: &[i32])->i32 {
//     let mut min_jump =0;
//     for i in jp{
//         if *i< min_jump {
//             return i ;
//         }
//     }
//     0
// }

fn find_min(jp: &[i32])->i32{
        let n = jp.len();
        if n <= 1 {
            return 0;
        }

        let mut jumps = 0;
        let mut current_end = 0;
        let mut farthest = 0;

        for i in 0..n - 1 {
            farthest = farthest.max(i + jp[i] as usize);

            if i == current_end {
                jumps += 1;
                current_end = farthest;

                if current_end >= n - 1 {
                    break;
                }
            }
        }

        jumps
    }

