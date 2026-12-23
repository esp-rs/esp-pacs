#[doc = "Register `REF_80M_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REF_80M_CTRL0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "need_des\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SEL {
    #[doc = "0: BBPLL_CLK divided by 6 (80 MHz)."]
    Bbpll  = 0,
    #[doc = "1: XTALx2 clock (80 MHz)."]
    Xtalx2 = 1,
}
impl From<SEL> for bool {
    #[inline(always)]
    fn from(variant: SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SEL {
        match self.bits {
            false => SEL::Bbpll,
            true => SEL::Xtalx2,
        }
    }
    #[doc = "BBPLL_CLK divided by 6 (80 MHz)."]
    #[inline(always)]
    pub fn is_bbpll(&self) -> bool {
        *self == SEL::Bbpll
    }
    #[doc = "XTALx2 clock (80 MHz)."]
    #[inline(always)]
    pub fn is_xtalx2(&self) -> bool {
        *self == SEL::Xtalx2
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "BBPLL_CLK divided by 6 (80 MHz)."]
    #[inline(always)]
    pub fn bbpll(self) -> &'a mut REG::W {
        self.variant(SEL::Bbpll)
    }
    #[doc = "XTALx2 clock (80 MHz)."]
    #[inline(always)]
    pub fn xtalx2(self) -> &'a mut REG::W {
        self.variant(SEL::Xtalx2)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn sel(&self) -> crate::BitReader<SEL> {
        <crate::BitReader<SEL>>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn mux_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn clk_div_num(&mut self) -> crate::FieldWriter<'_, REF_80M_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, REF_80M_CTRL0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, REF_80M_CTRL0_SPEC> {
        <crate::BitWriter<'_, REF_80M_CTRL0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn sel(&mut self) -> crate::BitWriter<'_, REF_80M_CTRL0_SPEC, SEL> {
        <crate::BitWriter<'_, REF_80M_CTRL0_SPEC, SEL>>::new(self, 9)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn mux_clk_en(&mut self) -> crate::BitWriter<'_, REF_80M_CTRL0_SPEC> {
        <crate::BitWriter<'_, REF_80M_CTRL0_SPEC>>::new(self, 10)
    }
}
#[doc = "`REF_80M_CTRL0` register"]
pub struct REF_80M_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for REF_80M_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0505;
}
