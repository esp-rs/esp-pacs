#[doc = "Register `PERI_CLK_CTRL111` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_CLK_CTRL111` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Reserved\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum UART_CLK_SRC {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: PLL_F80M_CLK."]
    PllF80m = 2,
}
impl From<UART_CLK_SRC> for u8 {
    #[inline(always)]
    fn from(variant: UART_CLK_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for UART_CLK_SRC {
    type Ux = u8;
}
impl crate::IsEnum for UART_CLK_SRC {}
impl crate::FieldReader<UART_CLK_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<UART_CLK_SRC> {
        match self.bits {
            0 => Some(UART_CLK_SRC::Xtal),
            1 => Some(UART_CLK_SRC::RcFast),
            2 => Some(UART_CLK_SRC::PllF80m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == UART_CLK_SRC::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == UART_CLK_SRC::RcFast
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn is_pll_f80m(&self) -> bool {
        *self == UART_CLK_SRC::PllF80m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, UART_CLK_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(UART_CLK_SRC::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(UART_CLK_SRC::RcFast)
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn pll_f80m(self) -> &'a mut REG::W {
        self.variant(UART_CLK_SRC::PllF80m)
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
    pub fn uart0_sclk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn uart0_sclk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn uart0_sclk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:25 - Reserved"]
    #[inline(always)]
    pub fn uart1_clk_src_sel(&self) -> crate::FieldReader<UART_CLK_SRC> {
        <crate::FieldReader<UART_CLK_SRC>>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn uart1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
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
    pub fn uart0_sclk_div_num(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL111_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL111_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn uart0_sclk_div_numerator(&mut self) -> crate::FieldWriter<'_, PERI_CLK_CTRL111_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL111_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Reserved"]
    #[inline(always)]
    pub fn uart0_sclk_div_denominator(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL111_SPEC, 8> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL111_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:25 - Reserved"]
    #[inline(always)]
    pub fn uart1_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_CLK_CTRL111_SPEC, 2, UART_CLK_SRC> {
        <crate::FieldWriter<'_, PERI_CLK_CTRL111_SPEC, 2, UART_CLK_SRC>>::new(self, 24)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn uart1_clk_en(&mut self) -> crate::BitWriter<'_, PERI_CLK_CTRL111_SPEC> {
        <crate::BitWriter<'_, PERI_CLK_CTRL111_SPEC>>::new(self, 26)
    }
}
#[doc = "`PERI_CLK_CTRL111` register"]
pub struct PERI_CLK_CTRL111_SPEC;
unsafe impl crate::RegisterSpec for PERI_CLK_CTRL111_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0400_0000;
}
