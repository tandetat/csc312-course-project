#[derive(Debug, Clone)]
pub enum TExp {
    Atom(&'static str),
    TList(Vec<TExp>),
}
  
  pub fn texp_to_string(e: &TExp) -> String {
    match e {
      &TExp::Atom(val) => String::from(val),
      // This next line is convoluted, but I'm just mapping the function to the TList
      // Then folding the list into one String object
      TExp::TList(exps) => exps.iter()
      .map(|exp| texp_to_string(exp))
      .fold(String::new(), 
      |mut output: String , exp: String| 
      {
        output.push_str(exp.as_str()); 
        output
    } 
    )
    }
  }
  