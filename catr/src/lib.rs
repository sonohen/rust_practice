use clap::Parser;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Config {
    #[arg()]
    files: Vec<String>,

    /// Number lines
    #[arg(short = 'n', long, conflicts_with = "number_nonblank_lines")]
    number_lines: bool,

    /// Number nonblank lines
    #[arg(short = 'b', long, conflicts_with = "number_lines")]
    number_nonblank_lines: bool,
}

type MyResult<T> = Result<T, Box<dyn Error>>;

pub fn run(config: Config) -> MyResult<()> {
    for filename in config.files {
        let buf = open(&filename);
        let i = 1;
        match buf {
            Err(err) => eprintln!("Failed to open {}: {}", filename, err),
            Ok(_) => {
                for result in BufReader::new(File::open(filename)?).lines() {
                    let l = result?;
                    let mut s = "";

                    if config.number_lines {
                        s = format!("{} ", i);
                    }

                    println!("{}{}", s, l);
                    let _i = i + 1;
                }
            }
        }
    }
    Ok(())
}

pub fn get_args() -> MyResult<Config> {
    let args = Config::parse();
    Ok(args)
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}
