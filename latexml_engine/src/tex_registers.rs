//! TeX Registers
//!
//! Core TeX Implementation for LaTeXML

use crate::prelude::*;
LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Registers Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  //======================================================================
  // Accessing Registers
  //----------------------------------------------------------------------
  // \count            iq assigns an integer to a \count register.
  // \dimen            iq assigns a <dimen> to a \dimen register.
  // \skip             iq assigns <glue> to a \skip register.
  // \muskip           iq assigns <muglue> to a \muskip register.
  // \toks             iq assigns <replacement text> to a \toks register.

  DefRegister!("\\count Number"  => Number::new(0));
  DefRegister!("\\dimen Number"  => Dimension::new(0));
  DefRegister!("\\skip Number"   => Glue::new(0));
  DefRegister!("\\muskip Number" => MuGlue::new(0));
  DefRegister!("\\toks Number"   => Tokens!());

  //======================================================================
  // Defining Registers, shorthands
  //----------------------------------------------------------------------
  // \countdef         c  creates a symbolic name for a \count register.
  // \dimendef         c  creates a symbolic name for a \dimen register.
  // \skipdef          c  creates a symbolic name for a \skip register.
  // \muskipdef        c  creates a symbolic name for a \muskip register.
  // \toksdef          c  creates a symbolic name for a \toks register.
  DefPrimitive!("\\countdef RedefinableToken SkipSpaces", sub[(cs)] {
    shorthand_def(cs, "\\count", Number::new(0).into())
  });
  DefPrimitive!("\\dimendef RedefinableToken SkipSpaces", sub[(cs)] {
    shorthand_def(cs, "\\dimen", Dimension::new(0).into())
  });
  DefPrimitive!("\\skipdef RedefinableToken SkipSpaces", sub[(cs)] {
    shorthand_def(cs, "\\skip", Glue::new(0).into())
  });
  DefPrimitive!("\\muskipdef RedefinableToken SkipSpaces", sub[(cs)] {
    shorthand_def(cs, "\\muskip", MuGlue::new(0).into())
  });
  DefPrimitive!("\\toksdef RedefinableToken SkipSpaces", sub[(cs)] {
    shorthand_def(cs, "\\toks", Tokens!().into())
  });

  // Candidate for use defining plain's \alloc@ and latex's \e@alloc
  DefMacro!("\\lx@alloc@ DefToken {} {} DefToken", sub[(typ,tracker,allocator,cs)] {
    use latexml_core::binding::def::dialect::{allocate_register, skip_insert_registers};
    let type_str = typ.to_string();
    let tracker_str = tracker.to_string();
    let allocator_str = allocator.to_string();
    // Check if allocator is a register-shorthand type (\countdef, \dimendef, etc.)
    let is_stored = matches!(allocator_str.as_str(),
      "\\countdef" | "\\dimendef" | "\\skipdef" | "\\muskipdef" | "\\toksdef");
    let next = if is_stored {
      // Use the register allocation system
      if let Some(addr) = allocate_register(&type_str, &cs.to_string())? {
        // Extract the number part from e.g. "\\count256"
        addr.trim_start_matches(&type_str).to_string()
      } else {
        s!("0")
      }
    } else {
      let xnext = lookup_number(&tracker_str).unwrap_or_else(|| Number::new(0));
      skip_insert_registers(&type_str, xnext.value_of() + 1).to_string()
    };
    assign_value(&tracker_str,
      Number::new(next.parse::<i64>().unwrap_or(0)), Some(Scope::Global));
    let mut result: Vec<Token> = vec![T_CS!("\\allocationnumber")];
    result.extend(Explode!(next));
    result.push(T_CS!("\\relax"));
    result.push(T_CS!("\\global"));
    result.extend(allocator.unlist());
    result.push(cs);
    result.push(T_OTHER!("="));
    result.push(T_CS!("\\allocationnumber"));
    result
  });

  // Out of place, but utility for LaTeX-style \the<ctr>; used by Package's NewCounter
  DefMacro!("\\lx@counter@arabic{}", sub[(ctr)] {
    let ctr_name = Expand!(ctr).to_string();
    ExplodeText!(CounterValue!(&ctr_name).value_of())
  });

  //======================================================================
  // Numeric Registers
  //----------------------------------------------------------------------
  // \advance          c  increases or decreases a numeric variable.
  // \multiply         c  multiplies a register by an integer.
  // \divide           c  divides a register by an integer.

  // tex.web §1236-1237 `do_register_command`: a token that is no register is an error and the
  // command returns there, reading no `by` and no operand — `\divide\relax by 2` typesets "by 2",
  // as pdflatex (Perl reads on and defines the token a register, KNOWN_PERL_ERRORS #390). So
  // `by` and the operand are read here, after a valid variable (57ce; repro
  // expansion-primitives/register_command_on_a_non_register).
  DefPrimitive!("\\advance Variable", sub[(var)] {
    if let ArgWrap::RegisterDefinition(dbox) = var {
      read_by_keyword()?;
      let (defn_token, inner) = *dbox;
      let defn_token_str = defn_token.to_string();
      if !defn_token_str.is_empty() && defn_token_str != "missing" {
        let defn_opt = lookup_register_definition(&defn_token);
        let _token_guard = local_current_token_guard(defn_token);
        if let Some(defn) = defn_opt {
          let reads = inexact_length_reads();
          let summand = read_value(defn.register_type().unwrap())?;
          let defn_args : Vec<ArgWrap> = inner.clone();
          let sum = defn.value_of(inner).unwrap_or_default().add(summand);
          note_length_assigned(defn_token.get_cs_name(), sum.clone().value_of(), reads);
          defn.set_value(sum, None, defn_args)?;
        } else {
          let message = s!("\\advance expected a defined variable for {:?}, found no definition",
          defn_token_str);
          Error!("expected","definition", message);
        }
      }
    }
    // An arithmetic assignment is a prefixed command: the `\afterassignment`
    // token goes in right after it (tex.web §1211 `done:`, §1269), reached
    // after §1236 do_register_command even on an error. It stayed pending and fired
    // at a later assignment; pstricks' raw `\psaddtolength` depends on it
    // (lsc). Perl never fires it (KNOWN_PERL_ERRORS #257). Guard:
    // `perfect_kernel_batch56::afterassignment_fires_after_arithmetic`.
    after_assignment()?;
  });

  DefPrimitive!("\\multiply Variable", sub[(var)] {
    if let ArgWrap::RegisterDefinition(dbox) = var {
      read_by_keyword()?;
      let scale = read_number()?;
      let (varname, inner) = *dbox;
      // Upgrade: Why are the arguments used twice here? Is there a way to avoid cloning them?
      match lookup_register_definition(&varname) { Some(defn) => {
        let defn_args : Vec<ArgWrap> = inner.clone();
        let reads = inexact_length_reads();
        let product = defn.value_of(inner).unwrap_or_default().multiply(scale);
        note_length_assigned(varname.get_cs_name(), product.clone().value_of(), reads);
        defn.set_value(product, None, defn_args)?;
      } _ => {
        let message =
          s!("\\multiply expected a defined variable for {:?}, found no definition", varname);
        Error!("expected","definition", message);
      }}
    }
    after_assignment()?; // tex.web §1269, as for `\advance`
  });

  DefPrimitive!("\\divide Variable", sub[(var)] {
    if let ArgWrap::RegisterDefinition(dbox) = var {
      read_by_keyword()?;
      let scale = read_number()?;
      let (varname, inner) = *dbox;
      // Upgrade: Why are the arguments used twice here? Is there a way to avoid cloning them?
      let defn_args : Vec<ArgWrap> = inner.clone();
      match lookup_register_definition(&varname) { Some(defn) => {
        let reads = inexact_length_reads();
        let defn_value = defn.value_of(inner).unwrap_or_default();
        let mut denominator = scale.value_f64();
        if denominator == 0.0 {
          Error!("misdefined", scale, "Illegal \\divide by 0; assuming 1");
          denominator = 1.0;
        }
        let quotient = defn_value.divide(Float::new_f64(denominator));
        note_length_assigned(varname.get_cs_name(), quotient.clone().value_of(), reads);
        defn.set_value(quotient, None, defn_args)?;
      } _ => {
        let message =
          s!("\\divide expected a defined variable for {:?}, found no definition", varname);
        Error!("expected","definition", message);
      }}
    }
    after_assignment()?; // tex.web §1269, as for `\advance`
  });
});

/// The optional `by` of `\advance`, `\multiply` and `\divide`, read ahead of the operand as its first token is
/// (`gullet::operand_lookahead`: a deposit's emptied field gives its value, DEPN).
fn read_by_keyword() -> Result<()> {
  let _operand = operand_lookahead();
  read_keyword(&["by"])?;
  Ok(())
}

/// Note that these define a "shorthand" for eg. \count123, but are NOT macros!
pub fn shorthand_def(cs: Token, address_type: &str, init: RegisterValue) -> Result<()> {
  // A length register the document allocates (`\newdimen`, `\newskip`): the panel grid rule's
  // `note_length_allocated`.
  if matches!(address_type, "\\dimen" | "\\skip") {
    crate::latex_constructs::note_length_allocated(&cs);
  }
  // Let w/o AfterAssign
  let relax_meaning = lookup_meaning(&TOKEN_RELAX).unwrap();
  assign_meaning(&cs, relax_meaning, None);
  // tex.web §1224: the optional `=` is read with expansion (§405), as for `\chardef`.
  read_keyword(&["="])?;
  // define
  let num = read_number()?;
  let address = s!("{address_type}{}", num.value_of());
  // tex.web §1224 `define`: the shorthand is local unless `\global`, as `\chardef`'s is
  // (`def_register` installs globally, for bindings). pgfutil-common.tex:611-620's grouped
  // `\dimendef\rb=5` left a document's `\rb` macro a dimen register (2003.08372: 662
  // "Missing $", TooManyErrors; Perl's `DefRegisterI` alike). The register keeps its value.
  let options = Some(RegisterOptions {
    address: Some(address),
    local: true,
    ..RegisterOptions::default()
  });
  def_register(cs, None, init, options)?;
  after_assignment()?;
  Ok(())
}
