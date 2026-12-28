use crate::param::Param;

pub enum NoiseAndGrain<'a> {
  FractalNoise {
    size: Param<'a>,
    complexity: Param<'a>,
    contrast: Param<'a>,
    evolution: Param<'a>,
  },
}
