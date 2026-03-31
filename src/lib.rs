use pyo3::prelude::*;

#[pyfunction]
fn dna_to_rna(dna: &str ) -> PyResult<String> {
    let mut rna= String::new();

    for base in dna.chars(){
        let rna_base = match base{
            'A' => 'U',
            'T' => 'A',
            'G' => 'C',
            'C' => 'G',
            _ => return Ok("Invalid DNA sequence".to_string()),
        };
        rna.push(rna_base);
    }
    Ok(rna)
}

#[pyfunction]
fn rna_to_dna(rna: &str) -> PyResult<String> {
    let mut dna= String::new();

    for base in rna.chars(){
        let dna_base = match base{
            'U' => 'A',
            'A' => 'T',
            'G' => 'C',
            'C' => 'G',
            _ => return Ok("Invalid RNA sequence".to_string()),
        };
        dna.push(dna_base);
    }
    Ok(dna)   
}

#[pyfunction]
fn gc_content(sequence: &str) -> PyResult<f64>{
    let gc_count=sequence.chars().filter(|&c | c=='G' || c=='C').count();
    let length=sequence.len();
    if length==0 {
        return Ok(0.0);
    }
    Ok(gc_count as f64/ length as f64)
}

#[pyfunction]
fn drug_binding_score(dna: &str) -> PyResult<f64>{
    let mut score=0.0;
    for base in dna.chars(){
        match base{
            'G'|'C' => score +=2.0,
            'A'|'T' => score +=1.0,
            _ => return Ok(-1.0),
        }
    }
    Ok(score/dna.len() as f64)
}

#[pyfunction]
fn has_motif(dna: &str ,motif: &str) -> PyResult<bool>{
    Ok(dna.contains(motif))
}

#[pyfunction]
fn reverse_complement(dna: &str) -> PyResult<String>{
    let mut rev_comp = String:: new();
    for base in dna.chars().rev(){
        let comp=match base{
            'A'=>'T',
            'T'=>'A',
            'G'=>'C',
            'C'=>'G',
            _ => return Ok("Invalid Sequence".to_string()),
        };
        rev_comp.push(comp);
    };
    Ok(rev_comp)
}


#[pymodule]
fn sprocket_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(dna_to_rna,m)?)?;
    m.add_function(wrap_pyfunction!(rna_to_dna,m)?)?;
    m.add_function(wrap_pyfunction!(gc_content,m)?)?;
    m.add_function(wrap_pyfunction!(drug_binding_score,m)?)?;
    m.add_function(wrap_pyfunction!(has_motif,m)?)?;
    m.add_function(wrap_pyfunction!(reverse_complement,m)?)?;

    Ok(())
}
