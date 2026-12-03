#[doc = "Register `CTRL_32K_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL_32K_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Configures the 32KHz clock for TIMER_GROUP.\\\\ 0 (default): RC32K_CLK\\\\ 1: XTAL32K_CLK\\\\ 2: OSC_SLOW_CLK\\\\ 3: RC_SLOW_CLK\\\\ 4: RC_FAST_CLK\\\\"]
    #[inline(always)]
    pub fn _32k_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 8:15 - When PCR_32K_SEL set as 4, This field PCR_FOSC_TICK_NUM is used to set the divider number of fosc."]
    #[inline(always)]
    pub fn fosc_tick_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the 32KHz clock for TIMER_GROUP.\\\\ 0 (default): RC32K_CLK\\\\ 1: XTAL32K_CLK\\\\ 2: OSC_SLOW_CLK\\\\ 3: RC_SLOW_CLK\\\\ 4: RC_FAST_CLK\\\\"]
    #[inline(always)]
    pub fn _32k_sel(&mut self) -> crate::FieldWriter<'_, CTRL_32K_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, CTRL_32K_CONF_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - When PCR_32K_SEL set as 4, This field PCR_FOSC_TICK_NUM is used to set the divider number of fosc."]
    #[inline(always)]
    pub fn fosc_tick_num(&mut self) -> crate::FieldWriter<'_, CTRL_32K_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CTRL_32K_CONF_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`CTRL_32K_CONF` register"]
pub struct CTRL_32K_CONF_SPEC;
unsafe impl crate::RegisterSpec for CTRL_32K_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0700;
}
