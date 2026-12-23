#[doc = "Register `SEC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEC_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the clock source for the External Memory Encryption and Decryption module.\\\\ 0(default): XTAL_CLK\\\\ 1 RC_FAST_CLK\\\\ 2: PLL_F480M_CLK\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SEC_CLK_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast   = 1,
    #[doc = "2: PLL_F480M_CLK."]
    PllF480m = 2,
}
impl From<SEC_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: SEC_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SEC_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for SEC_CLK_SEL {}
impl crate::FieldReader<SEC_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SEC_CLK_SEL> {
        match self.bits {
            0 => Some(SEC_CLK_SEL::Xtal),
            1 => Some(SEC_CLK_SEL::RcFast),
            2 => Some(SEC_CLK_SEL::PllF480m),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == SEC_CLK_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == SEC_CLK_SEL::RcFast
    }
    #[doc = "PLL_F480M_CLK."]
    #[inline(always)]
    pub fn is_pll_f480m(&self) -> bool {
        *self == SEC_CLK_SEL::PllF480m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SEC_CLK_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(SEC_CLK_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(SEC_CLK_SEL::RcFast)
    }
    #[doc = "PLL_F480M_CLK."]
    #[inline(always)]
    pub fn pll_f480m(self) -> &'a mut REG::W {
        self.variant(SEC_CLK_SEL::PllF480m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Configures the clock source for the External Memory Encryption and Decryption module.\\\\ 0(default): XTAL_CLK\\\\ 1 RC_FAST_CLK\\\\ 2: PLL_F480M_CLK\\\\"]
    #[inline(always)]
    pub fn sec_clk_sel(&self) -> crate::FieldReader<SEC_CLK_SEL> {
        <crate::FieldReader<SEC_CLK_SEL>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set 1 to reset sec module"]
    #[inline(always)]
    pub fn sec_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures the clock source for the External Memory Encryption and Decryption module.\\\\ 0(default): XTAL_CLK\\\\ 1 RC_FAST_CLK\\\\ 2: PLL_F480M_CLK\\\\"]
    #[inline(always)]
    pub fn sec_clk_sel(&mut self) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 2, SEC_CLK_SEL> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 2, SEC_CLK_SEL>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set 1 to reset sec module"]
    #[inline(always)]
    pub fn sec_rst_en(&mut self) -> crate::BitWriter<'_, SEC_CONF_SPEC> {
        <crate::BitWriter<'_, SEC_CONF_SPEC>>::new(self, 2)
    }
}
#[doc = "`SEC_CONF` register"]
pub struct SEC_CONF_SPEC;
unsafe impl crate::RegisterSpec for SEC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
