#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This bit is used to set the frequency of slow_clk. 1'b1:80mhz 1'b0:8mhz\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum APB_CLK_SEL {
    #[doc = "0: 8 MHz RC_FAST_CLK (CK8M)."]
    RcFast = 0,
    #[doc = "1: 80 MHz APB_CLK."]
    Apb    = 1,
}
impl From<APB_CLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: APB_CLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<APB_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> APB_CLK_SEL {
        match self.bits {
            false => APB_CLK_SEL::RcFast,
            true => APB_CLK_SEL::Apb,
        }
    }
    #[doc = "8 MHz RC_FAST_CLK (CK8M)."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == APB_CLK_SEL::RcFast
    }
    #[doc = "80 MHz APB_CLK."]
    #[inline(always)]
    pub fn is_apb(&self) -> bool {
        *self == APB_CLK_SEL::Apb
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, APB_CLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "8 MHz RC_FAST_CLK (CK8M)."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(APB_CLK_SEL::RcFast)
    }
    #[doc = "80 MHz APB_CLK."]
    #[inline(always)]
    pub fn apb(self) -> &'a mut REG::W {
        self.variant(APB_CLK_SEL::Apb)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - This bit is used to set the frequency of slow_clk. 1'b1:80mhz 1'b0:8mhz"]
    #[inline(always)]
    pub fn apb_clk_sel(&self) -> crate::BitReader<APB_CLK_SEL> {
        <crate::BitReader<APB_CLK_SEL>>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This bit is used to set the frequency of slow_clk. 1'b1:80mhz 1'b0:8mhz"]
    #[inline(always)]
    pub fn apb_clk_sel(&mut self) -> crate::BitWriter<'_, CONF_SPEC, APB_CLK_SEL> {
        <crate::BitWriter<'_, CONF_SPEC, APB_CLK_SEL>>::new(self, 0)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
