#[doc = "Register `PERI_CLK_CTRL10` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL10` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum I2C_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal   = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast = 1,
}
impl From<I2C_CLK_SRC> for bool {
    #[inline(always)]
    fn from(variant: I2C_CLK_SRC) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<I2C_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> I2C_CLK_SRC {
        match self.bits {
            false => I2C_CLK_SRC::Xtal,
            true => I2C_CLK_SRC::RcFast,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == I2C_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == I2C_CLK_SRC::RcFast
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, I2C_CLK_SRC>
where
    REG: crate::RegisterSpec,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(I2C_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(I2C_CLK_SRC::RcFast)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn i2c0_clk_src_sel(&self) -> crate::BitReader<I2C_CLK_SRC> {
        <crate::BitReader<I2C_CLK_SRC>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn i2c0_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:9 - Reserved"]
    #[inline(always)]
    pub fn i2c0_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0xff) as u8)
    }
    #[doc = "Bits 10:17 - Reserved"]
    #[inline(always)]
    pub fn i2c0_clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0xff) as u8)
    }
    #[doc = "Bits 18:25 - Reserved"]
    #[inline(always)]
    pub fn i2c0_clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0xff) as u8)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn i2c1_clk_src_sel(&self) -> crate::BitReader<I2C_CLK_SRC> {
        <crate::BitReader<I2C_CLK_SRC>>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn i2c1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn i2c0_clk_src_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL10_SPEC, I2C_CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL10_SPEC, I2C_CLK_SRC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn i2c0_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL10_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL10_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:9 - Reserved"]
    #[inline(always)]
    pub fn i2c0_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL10_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL10_SPEC, 8>>::new(self, 2)
    }
    #[doc = "Bits 10:17 - Reserved"]
    #[inline(always)]
    pub fn i2c0_clk_div_numerator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL10_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL10_SPEC, 8>>::new(self, 10)
    }
    #[doc = "Bits 18:25 - Reserved"]
    #[inline(always)]
    pub fn i2c0_clk_div_denominator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL10_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL10_SPEC, 8>>::new(self, 18)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn i2c1_clk_src_sel(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL10_SPEC, I2C_CLK_SRC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL10_SPEC, I2C_CLK_SRC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn i2c1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL10_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL10_SPEC>>::new(self, 27)
    }
}
#[doc = "`PERI_CLK_CTRL10` register"]
pub struct PERI_CLK_CTRL10_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL10_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
