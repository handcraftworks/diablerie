use crate::param::Param;

pub enum Distort<'a> {
  TurbulentDisplace { amount: Param<'a>, size: Param<'a>, evolution: Param<'a> },
}
