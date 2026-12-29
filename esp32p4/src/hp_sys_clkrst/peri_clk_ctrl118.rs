#[doc = "Register `PERI_CLK_CTRL118` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL118` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PARLIO_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast   = 1,
    #[doc = "2: PLL_F160M_CLK."]
    PllF160m = 2,
    #[doc = "3: External clock from PAD_PARLIO_TX_CLK."]
    External = 3,
}
impl From<PARLIO_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: PARLIO_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PARLIO_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for PARLIO_CLK_SRC {}
impl crate::FieldReader<PARLIO_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PARLIO_CLK_SRC {
        match self.bits {
            0 => PARLIO_CLK_SRC::Xtal,
            1 => PARLIO_CLK_SRC::RcFast,
            2 => PARLIO_CLK_SRC::PllF160m,
            3 => PARLIO_CLK_SRC::External,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == PARLIO_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == PARLIO_CLK_SRC::RcFast
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == PARLIO_CLK_SRC::PllF160m
    }
    #[doc = "External clock from PAD_PARLIO_TX_CLK."]
    #[inline(always)]
    pub fn is_external(&self) -> bool {
        *self == PARLIO_CLK_SRC::External
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, PARLIO_CLK_SRC, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(PARLIO_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(PARLIO_CLK_SRC::RcFast)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(PARLIO_CLK_SRC::PllF160m)
    }
    #[doc = "External clock from PAD_PARLIO_TX_CLK."]
    #[inline(always)]
    pub fn external(self) -> &'a mut REG::W {
        self.variant(PARLIO_CLK_SRC::External)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn parlio_rx_clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn parlio_rx_clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:17 - Reserved"]
    #[inline(always)]
    pub fn parlio_tx_clk_src_sel(&self) -> crate::FieldReader<PARLIO_CLK_SRC> {
        <crate::FieldReader<PARLIO_CLK_SRC>>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn parlio_tx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:26 - Reserved"]
    #[inline(always)]
    pub fn parlio_tx_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Reserved"]
    #[inline(always)]
    pub fn parlio_rx_clk_div_numerator(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL118_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL118_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn parlio_rx_clk_div_denominator(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL118_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL118_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:17 - Reserved"]
    #[inline(always)]
    pub fn parlio_tx_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL118_SPEC, 2, PARLIO_CLK_SRC, crate::Safe> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL118_SPEC, 2, PARLIO_CLK_SRC, crate::Safe>>::new(
            self, 16,
        )
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn parlio_tx_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL118_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL118_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:26 - Reserved"]
    #[inline(always)]
    pub fn parlio_tx_clk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL118_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL118_SPEC, 8>>::new(self, 19)
    }
}
#[doc = "`PERI_CLK_CTRL118` register"]
pub struct PERI_CLK_CTRL118_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL118_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
