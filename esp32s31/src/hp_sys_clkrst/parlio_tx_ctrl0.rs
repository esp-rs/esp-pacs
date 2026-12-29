#[doc = "Register `PARLIO_TX_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PARLIO_TX_CTRL0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "need_des\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK_SRC_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast   = 1,
    #[doc = "2: PLL_F160M_CLK."]
    PllF160m = 2,
    #[doc = "3: External clock from chip pin."]
    External = 3,
}
impl From<CLK_SRC_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CLK_SRC_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK_SRC_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CLK_SRC_SEL {}
impl crate::FieldReader<CLK_SRC_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLK_SRC_SEL {
        match self.bits {
            0 => CLK_SRC_SEL::Xtal,
            1 => CLK_SRC_SEL::RcFast,
            2 => CLK_SRC_SEL::PllF160m,
            3 => CLK_SRC_SEL::External,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CLK_SRC_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CLK_SRC_SEL::RcFast
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == CLK_SRC_SEL::PllF160m
    }
    #[doc = "External clock from chip pin."]
    #[inline(always)]
    pub fn is_external(&self) -> bool {
        *self == CLK_SRC_SEL::External
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLK_SRC_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::RcFast)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::PllF160m)
    }
    #[doc = "External clock from chip pin."]
    #[inline(always)]
    pub fn external(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::External)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn force_norst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&self) -> crate::FieldReader<CLK_SRC_SEL> {
        <crate::FieldReader<CLK_SRC_SEL>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:12 - need_des"]
    #[inline(always)]
    pub fn clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0xff) as u8)
    }
    #[doc = "Bits 13:20 - need_des"]
    #[inline(always)]
    pub fn clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0xff) as u8)
    }
    #[doc = "Bits 21:28 - need_des"]
    #[inline(always)]
    pub fn clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn rst_en(&mut self) -> crate::BitWriter<'_, PARLIO_TX_CTRL0_SPEC> {
        <crate::BitWriter<'_, PARLIO_TX_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn force_norst(&mut self) -> crate::BitWriter<'_, PARLIO_TX_CTRL0_SPEC> {
        <crate::BitWriter<'_, PARLIO_TX_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PARLIO_TX_CTRL0_SPEC, 2, CLK_SRC_SEL, crate::Safe> {
        <crate::FieldWriter<'_, PARLIO_TX_CTRL0_SPEC, 2, CLK_SRC_SEL, crate::Safe>>::new(self, 2)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, PARLIO_TX_CTRL0_SPEC> {
        <crate::BitWriter<'_, PARLIO_TX_CTRL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:12 - need_des"]
    #[inline(always)]
    pub fn clk_div_num(&mut self) -> crate::FieldWriter<'_, PARLIO_TX_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, PARLIO_TX_CTRL0_SPEC, 8>>::new(self, 5)
    }
    #[doc = "Bits 13:20 - need_des"]
    #[inline(always)]
    pub fn clk_div_numerator(&mut self) -> crate::FieldWriter<'_, PARLIO_TX_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, PARLIO_TX_CTRL0_SPEC, 8>>::new(self, 13)
    }
    #[doc = "Bits 21:28 - need_des"]
    #[inline(always)]
    pub fn clk_div_denominator(&mut self) -> crate::FieldWriter<'_, PARLIO_TX_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, PARLIO_TX_CTRL0_SPEC, 8>>::new(self, 21)
    }
}
#[doc = "`PARLIO_TX_CTRL0` register"]
pub struct PARLIO_TX_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for PARLIO_TX_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
