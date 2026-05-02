use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
     #[arg(short = 'n', long)]
     omit_newline: bool,
     #[arg(required = true)]
     text: Vec<String>,
}

fn main() {
     let args = Args::parse();

     let endline = if args.omit_newline { "" } else { "\n" };
     print!("{}{}", args.text.join(" "), endline);
}
