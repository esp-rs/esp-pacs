#[doc = "Register `TSENS_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TSENS_CTRL2` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "tsens clk select\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CLK_SEL {
    #[doc = "0: RC_FAST_CLK."]
    RcFast = 0,
    #[doc = "1: XTAL_CLK."]
    Xtal   = 1,
}
impl From<CLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: CLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLK_SEL {
        match self.bits {
            false => CLK_SEL::RcFast,
            true => CLK_SEL::Xtal,
        }
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CLK_SEL::RcFast
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CLK_SEL::Xtal
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::RcFast)
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::Xtal)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:11 - the time that power up tsens need wait"]
    #[inline(always)]
    pub fn xpd_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:13 - force power up tsens"]
    #[inline(always)]
    pub fn xpd_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - inv tsens clk"]
    #[inline(always)]
    pub fn clk_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - tsens clk select"]
    #[inline(always)]
    pub fn clk_sel(&self) -> crate::BitReader<CLK_SEL> {
        <crate::BitReader<CLK_SEL>>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - the time that power up tsens need wait"]
    #[inline(always)]
    pub fn xpd_wait(&mut self) -> crate::FieldWriter<'_, TSENS_CTRL2_SPEC, 12, u16> {
        <crate::FieldWriter<'_, TSENS_CTRL2_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:13 - force power up tsens"]
    #[inline(always)]
    pub fn xpd_force(&mut self) -> crate::FieldWriter<'_, TSENS_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, TSENS_CTRL2_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bit 14 - inv tsens clk"]
    #[inline(always)]
    pub fn clk_inv(&mut self) -> crate::BitWriter<'_, TSENS_CTRL2_SPEC> {
        <crate::BitWriter<'_, TSENS_CTRL2_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - tsens clk select"]
    #[inline(always)]
    pub fn clk_sel(&mut self) -> crate::BitWriter<'_, TSENS_CTRL2_SPEC, CLK_SEL> {
        <crate::BitWriter<'_, TSENS_CTRL2_SPEC, CLK_SEL>>::new(self, 15)
    }
}
#[doc = "`TSENS_CTRL2` register"]
pub struct TSENS_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for TSENS_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4002;
}
