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
#[doc = "xxxx\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SEC_CLK_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal    = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast  = 1,
    #[doc = "2: XTAL_X2_CLK (64 MHz; PLL_F64M_CLK in TRM)."]
    XtalX2  = 2,
    #[doc = "3: PLL_F96M_CLK."]
    PllF96m = 3,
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
    pub const fn variant(&self) -> SEC_CLK_SEL {
        match self.bits {
            0 => SEC_CLK_SEL::Xtal,
            1 => SEC_CLK_SEL::RcFast,
            2 => SEC_CLK_SEL::XtalX2,
            3 => SEC_CLK_SEL::PllF96m,
            _ => unreachable!(),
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
    #[doc = "XTAL_X2_CLK (64 MHz; PLL_F64M_CLK in TRM)."]
    #[inline(always)]
    pub fn is_xtal_x2(&self) -> bool {
        *self == SEC_CLK_SEL::XtalX2
    }
    #[doc = "PLL_F96M_CLK."]
    #[inline(always)]
    pub fn is_pll_f96m(&self) -> bool {
        *self == SEC_CLK_SEL::PllF96m
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SEC_CLK_SEL, crate::Safe>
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
    #[doc = "XTAL_X2_CLK (64 MHz; PLL_F64M_CLK in TRM)."]
    #[inline(always)]
    pub fn xtal_x2(self) -> &'a mut REG::W {
        self.variant(SEC_CLK_SEL::XtalX2)
    }
    #[doc = "PLL_F96M_CLK."]
    #[inline(always)]
    pub fn pll_f96m(self) -> &'a mut REG::W {
        self.variant(SEC_CLK_SEL::PllF96m)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - xxxx"]
    #[inline(always)]
    pub fn sec_clk_sel(&self) -> crate::FieldReader<SEC_CLK_SEL> {
        <crate::FieldReader<SEC_CLK_SEL>>::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - xxxx"]
    #[inline(always)]
    pub fn sec_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 2, SEC_CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 2, SEC_CLK_SEL, crate::Safe>>::new(self, 0)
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
