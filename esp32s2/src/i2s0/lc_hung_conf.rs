#[doc = "Register `LC_HUNG_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LC_HUNG_CONF` writer"]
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
    #[doc = "Bits 0:7 - I2S_TX_HUNG_INT interrupt or I2S_RX_HUNG_INT interrupt will be triggered when FIFO hung counter is equal to this value."]
    #[inline(always)]
    pub fn lc_fifo_timeout(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:10 - The bits are used to set the tick counter threshold. The tick counter is clocked by APB_CLK. The tick counter threshold is 88000/2^I2S_LC_FIFO_TIMEOUT_SHIFT. The tick counter is reset when it reaches the threshold."]
    #[inline(always)]
    pub fn lc_fifo_timeout_shift(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bit 11 - The enable bit for FIFO timeout."]
    #[inline(always)]
    pub fn lc_fifo_timeout_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - I2S_TX_HUNG_INT interrupt or I2S_RX_HUNG_INT interrupt will be triggered when FIFO hung counter is equal to this value."]
    #[inline(always)]
    pub fn lc_fifo_timeout(&mut self) -> crate::FieldWriter<'_, LC_HUNG_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, LC_HUNG_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:10 - The bits are used to set the tick counter threshold. The tick counter is clocked by APB_CLK. The tick counter threshold is 88000/2^I2S_LC_FIFO_TIMEOUT_SHIFT. The tick counter is reset when it reaches the threshold."]
    #[inline(always)]
    pub fn lc_fifo_timeout_shift(&mut self) -> crate::FieldWriter<'_, LC_HUNG_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, LC_HUNG_CONF_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bit 11 - The enable bit for FIFO timeout."]
    #[inline(always)]
    pub fn lc_fifo_timeout_ena(&mut self) -> crate::BitWriter<'_, LC_HUNG_CONF_SPEC> {
        <crate::BitWriter<'_, LC_HUNG_CONF_SPEC>>::new(self, 11)
    }
}
#[doc = "`LC_HUNG_CONF` register"]
pub struct LC_HUNG_CONF_SPEC;
unsafe impl crate::RegisterSpec for LC_HUNG_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0810;
}
