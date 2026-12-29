#[doc = "Register `CSR_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CSR_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Used to inicate the type of operation currently being performed\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FUNC {
    #[doc = "0: Cosine."]
    Cos     = 0,
    #[doc = "1: Sine."]
    Sin     = 1,
    #[doc = "2: Phase (atan2)."]
    Phase   = 2,
    #[doc = "3: Modulus (magnitude)."]
    Modulus = 3,
    #[doc = "4: Arctangent."]
    Arctan  = 4,
    #[doc = "5: Hyperbolic cosine."]
    Cosh    = 5,
    #[doc = "6: Hyperbolic sine."]
    Sinh    = 6,
    #[doc = "7: Inverse hyperbolic tangent."]
    Arctanh = 7,
    #[doc = "8: Natural logarithm."]
    Ln      = 8,
    #[doc = "9: Square root."]
    Sqrt    = 9,
}
impl From<FUNC> for u8 {
    #[inline(always)]
    fn from(variant: FUNC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FUNC {
    type Ux = u8;
}
impl crate::IsEnum for FUNC {}
impl crate::FieldReader<FUNC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FUNC> {
        match self.bits {
            0 => Some(FUNC::Cos),
            1 => Some(FUNC::Sin),
            2 => Some(FUNC::Phase),
            3 => Some(FUNC::Modulus),
            4 => Some(FUNC::Arctan),
            5 => Some(FUNC::Cosh),
            6 => Some(FUNC::Sinh),
            7 => Some(FUNC::Arctanh),
            8 => Some(FUNC::Ln),
            9 => Some(FUNC::Sqrt),
            _ => None,
        }
    }
    #[doc = "Cosine."]
    #[inline(always)]
    pub fn is_cos(&self) -> bool {
        *self == FUNC::Cos
    }
    #[doc = "Sine."]
    #[inline(always)]
    pub fn is_sin(&self) -> bool {
        *self == FUNC::Sin
    }
    #[doc = "Phase (atan2)."]
    #[inline(always)]
    pub fn is_phase(&self) -> bool {
        *self == FUNC::Phase
    }
    #[doc = "Modulus (magnitude)."]
    #[inline(always)]
    pub fn is_modulus(&self) -> bool {
        *self == FUNC::Modulus
    }
    #[doc = "Arctangent."]
    #[inline(always)]
    pub fn is_arctan(&self) -> bool {
        *self == FUNC::Arctan
    }
    #[doc = "Hyperbolic cosine."]
    #[inline(always)]
    pub fn is_cosh(&self) -> bool {
        *self == FUNC::Cosh
    }
    #[doc = "Hyperbolic sine."]
    #[inline(always)]
    pub fn is_sinh(&self) -> bool {
        *self == FUNC::Sinh
    }
    #[doc = "Inverse hyperbolic tangent."]
    #[inline(always)]
    pub fn is_arctanh(&self) -> bool {
        *self == FUNC::Arctanh
    }
    #[doc = "Natural logarithm."]
    #[inline(always)]
    pub fn is_ln(&self) -> bool {
        *self == FUNC::Ln
    }
    #[doc = "Square root."]
    #[inline(always)]
    pub fn is_sqrt(&self) -> bool {
        *self == FUNC::Sqrt
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 4, FUNC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Cosine."]
    #[inline(always)]
    pub fn cos(self) -> &'a mut REG::W {
        self.variant(FUNC::Cos)
    }
    #[doc = "Sine."]
    #[inline(always)]
    pub fn sin(self) -> &'a mut REG::W {
        self.variant(FUNC::Sin)
    }
    #[doc = "Phase (atan2)."]
    #[inline(always)]
    pub fn phase(self) -> &'a mut REG::W {
        self.variant(FUNC::Phase)
    }
    #[doc = "Modulus (magnitude)."]
    #[inline(always)]
    pub fn modulus(self) -> &'a mut REG::W {
        self.variant(FUNC::Modulus)
    }
    #[doc = "Arctangent."]
    #[inline(always)]
    pub fn arctan(self) -> &'a mut REG::W {
        self.variant(FUNC::Arctan)
    }
    #[doc = "Hyperbolic cosine."]
    #[inline(always)]
    pub fn cosh(self) -> &'a mut REG::W {
        self.variant(FUNC::Cosh)
    }
    #[doc = "Hyperbolic sine."]
    #[inline(always)]
    pub fn sinh(self) -> &'a mut REG::W {
        self.variant(FUNC::Sinh)
    }
    #[doc = "Inverse hyperbolic tangent."]
    #[inline(always)]
    pub fn arctanh(self) -> &'a mut REG::W {
        self.variant(FUNC::Arctanh)
    }
    #[doc = "Natural logarithm."]
    #[inline(always)]
    pub fn ln(self) -> &'a mut REG::W {
        self.variant(FUNC::Ln)
    }
    #[doc = "Square root."]
    #[inline(always)]
    pub fn sqrt(self) -> &'a mut REG::W {
        self.variant(FUNC::Sqrt)
    }
}
#[doc = "Instruct the cordic calculate cycle number\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PRES {
    #[doc = "0: 4 CORDIC iterations."]
    Iter4  = 0,
    #[doc = "1: 8 CORDIC iterations."]
    Iter8  = 1,
    #[doc = "2: 12 CORDIC iterations."]
    Iter12 = 2,
    #[doc = "3: 16 CORDIC iterations."]
    Iter16 = 3,
    #[doc = "4: 20 CORDIC iterations."]
    Iter20 = 4,
    #[doc = "5: 24 CORDIC iterations."]
    Iter24 = 5,
}
impl From<PRES> for u8 {
    #[inline(always)]
    fn from(variant: PRES) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PRES {
    type Ux = u8;
}
impl crate::IsEnum for PRES {}
impl crate::FieldReader<PRES> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PRES> {
        match self.bits {
            0 => Some(PRES::Iter4),
            1 => Some(PRES::Iter8),
            2 => Some(PRES::Iter12),
            3 => Some(PRES::Iter16),
            4 => Some(PRES::Iter20),
            5 => Some(PRES::Iter24),
            _ => None,
        }
    }
    #[doc = "4 CORDIC iterations."]
    #[inline(always)]
    pub fn is_iter4(&self) -> bool {
        *self == PRES::Iter4
    }
    #[doc = "8 CORDIC iterations."]
    #[inline(always)]
    pub fn is_iter8(&self) -> bool {
        *self == PRES::Iter8
    }
    #[doc = "12 CORDIC iterations."]
    #[inline(always)]
    pub fn is_iter12(&self) -> bool {
        *self == PRES::Iter12
    }
    #[doc = "16 CORDIC iterations."]
    #[inline(always)]
    pub fn is_iter16(&self) -> bool {
        *self == PRES::Iter16
    }
    #[doc = "20 CORDIC iterations."]
    #[inline(always)]
    pub fn is_iter20(&self) -> bool {
        *self == PRES::Iter20
    }
    #[doc = "24 CORDIC iterations."]
    #[inline(always)]
    pub fn is_iter24(&self) -> bool {
        *self == PRES::Iter24
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 4, PRES>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "4 CORDIC iterations."]
    #[inline(always)]
    pub fn iter4(self) -> &'a mut REG::W {
        self.variant(PRES::Iter4)
    }
    #[doc = "8 CORDIC iterations."]
    #[inline(always)]
    pub fn iter8(self) -> &'a mut REG::W {
        self.variant(PRES::Iter8)
    }
    #[doc = "12 CORDIC iterations."]
    #[inline(always)]
    pub fn iter12(self) -> &'a mut REG::W {
        self.variant(PRES::Iter12)
    }
    #[doc = "16 CORDIC iterations."]
    #[inline(always)]
    pub fn iter16(self) -> &'a mut REG::W {
        self.variant(PRES::Iter16)
    }
    #[doc = "20 CORDIC iterations."]
    #[inline(always)]
    pub fn iter20(self) -> &'a mut REG::W {
        self.variant(PRES::Iter20)
    }
    #[doc = "24 CORDIC iterations."]
    #[inline(always)]
    pub fn iter24(self) -> &'a mut REG::W {
        self.variant(PRES::Iter24)
    }
}
#[doc = "Result number\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DATA_COUNT {
    #[doc = "0: 1 value."]
    One = 0,
    #[doc = "1: 2 values."]
    Two = 1,
}
impl From<DATA_COUNT> for bool {
    #[inline(always)]
    fn from(variant: DATA_COUNT) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<DATA_COUNT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DATA_COUNT {
        match self.bits {
            false => DATA_COUNT::One,
            true => DATA_COUNT::Two,
        }
    }
    #[doc = "1 value."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == DATA_COUNT::One
    }
    #[doc = "2 values."]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == DATA_COUNT::Two
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, DATA_COUNT>
where
    REG: crate::RegisterSpec,
{
    #[doc = "1 value."]
    #[inline(always)]
    pub fn one(self) -> &'a mut REG::W {
        self.variant(DATA_COUNT::One)
    }
    #[doc = "2 values."]
    #[inline(always)]
    pub fn two(self) -> &'a mut REG::W {
        self.variant(DATA_COUNT::Two)
    }
}
#[doc = "Result Size, 0: q1.15, 1: q1.31\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DATA_SIZE {
    #[doc = "0: Q1.15 fixed-point format (16-bit)."]
    Q15 = 0,
    #[doc = "1: Q1.31 fixed-point format (32-bit)."]
    Q31 = 1,
}
impl From<DATA_SIZE> for bool {
    #[inline(always)]
    fn from(variant: DATA_SIZE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<DATA_SIZE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DATA_SIZE {
        match self.bits {
            false => DATA_SIZE::Q15,
            true => DATA_SIZE::Q31,
        }
    }
    #[doc = "Q1.15 fixed-point format (16-bit)."]
    #[inline(always)]
    pub fn is_q15(&self) -> bool {
        *self == DATA_SIZE::Q15
    }
    #[doc = "Q1.31 fixed-point format (32-bit)."]
    #[inline(always)]
    pub fn is_q31(&self) -> bool {
        *self == DATA_SIZE::Q31
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, DATA_SIZE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Q1.15 fixed-point format (16-bit)."]
    #[inline(always)]
    pub fn q15(self) -> &'a mut REG::W {
        self.variant(DATA_SIZE::Q15)
    }
    #[doc = "Q1.31 fixed-point format (32-bit)."]
    #[inline(always)]
    pub fn q31(self) -> &'a mut REG::W {
        self.variant(DATA_SIZE::Q31)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - Used to inicate the type of operation currently being performed"]
    #[inline(always)]
    pub fn func(&self) -> crate::FieldReader<FUNC> {
        <crate::FieldReader<FUNC>>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Instruct the cordic calculate cycle number"]
    #[inline(always)]
    pub fn pres(&self) -> crate::FieldReader<PRES> {
        <crate::FieldReader<PRES>>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - The scaling of Input argument"]
    #[inline(always)]
    pub fn scale(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 17:18 - Select Cordic Module data transfer Mode,2'd0: reg_in,reg_out, no zero mode, 2'd1: dma_in, reg_out, no zero mode, 2'd2: dma_loop, 2'd3: reg_in, reg_out, zero mode"]
    #[inline(always)]
    pub fn work_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - Result number"]
    #[inline(always)]
    pub fn res_num(&self) -> crate::BitReader<DATA_COUNT> {
        <crate::BitReader<DATA_COUNT>>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Argument number"]
    #[inline(always)]
    pub fn arg_num(&self) -> crate::BitReader<DATA_COUNT> {
        <crate::BitReader<DATA_COUNT>>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Result Size, 0: q1.15, 1: q1.31"]
    #[inline(always)]
    pub fn res_size(&self) -> crate::BitReader<DATA_SIZE> {
        <crate::BitReader<DATA_SIZE>>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Argument Size, 0: q1.15, 1: q1.31"]
    #[inline(always)]
    pub fn arg_size(&self) -> crate::BitReader<DATA_SIZE> {
        <crate::BitReader<DATA_SIZE>>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 29 - Used to synchronize register data to the computing core and start calculate"]
    #[inline(always)]
    pub fn update_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Used to indicate whether the operation all result has been stored in the result register"]
    #[inline(always)]
    pub fn res_all_rdy_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Used to indicate whether the operation result has been stored in the result register"]
    #[inline(always)]
    pub fn res_rdy_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Used to inicate the type of operation currently being performed"]
    #[inline(always)]
    pub fn func(&mut self) -> crate::FieldWriter<'_, CSR_CFG_SPEC, 4, FUNC> {
        <crate::FieldWriter<'_, CSR_CFG_SPEC, 4, FUNC>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Instruct the cordic calculate cycle number"]
    #[inline(always)]
    pub fn pres(&mut self) -> crate::FieldWriter<'_, CSR_CFG_SPEC, 4, PRES> {
        <crate::FieldWriter<'_, CSR_CFG_SPEC, 4, PRES>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - The scaling of Input argument"]
    #[inline(always)]
    pub fn scale(&mut self) -> crate::FieldWriter<'_, CSR_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, CSR_CFG_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 17:18 - Select Cordic Module data transfer Mode,2'd0: reg_in,reg_out, no zero mode, 2'd1: dma_in, reg_out, no zero mode, 2'd2: dma_loop, 2'd3: reg_in, reg_out, zero mode"]
    #[inline(always)]
    pub fn work_mode(&mut self) -> crate::FieldWriter<'_, CSR_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, CSR_CFG_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - Result number"]
    #[inline(always)]
    pub fn res_num(&mut self) -> crate::BitWriter<'_, CSR_CFG_SPEC, DATA_COUNT> {
        <crate::BitWriter<'_, CSR_CFG_SPEC, DATA_COUNT>>::new(self, 19)
    }
    #[doc = "Bit 20 - Argument number"]
    #[inline(always)]
    pub fn arg_num(&mut self) -> crate::BitWriter<'_, CSR_CFG_SPEC, DATA_COUNT> {
        <crate::BitWriter<'_, CSR_CFG_SPEC, DATA_COUNT>>::new(self, 20)
    }
    #[doc = "Bit 21 - Result Size, 0: q1.15, 1: q1.31"]
    #[inline(always)]
    pub fn res_size(&mut self) -> crate::BitWriter<'_, CSR_CFG_SPEC, DATA_SIZE> {
        <crate::BitWriter<'_, CSR_CFG_SPEC, DATA_SIZE>>::new(self, 21)
    }
    #[doc = "Bit 22 - Argument Size, 0: q1.15, 1: q1.31"]
    #[inline(always)]
    pub fn arg_size(&mut self) -> crate::BitWriter<'_, CSR_CFG_SPEC, DATA_SIZE> {
        <crate::BitWriter<'_, CSR_CFG_SPEC, DATA_SIZE>>::new(self, 22)
    }
    #[doc = "Bit 29 - Used to synchronize register data to the computing core and start calculate"]
    #[inline(always)]
    pub fn update_flag(&mut self) -> crate::BitWriter<'_, CSR_CFG_SPEC> {
        <crate::BitWriter<'_, CSR_CFG_SPEC>>::new(self, 29)
    }
}
#[doc = "`CSR_CFG` register"]
pub struct CSR_CFG_SPEC;
unsafe impl crate::RegisterSpec for CSR_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
