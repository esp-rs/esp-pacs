#[doc = "Register `XTAL32K_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `XTAL32K_CONF` writer"]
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
    #[doc = "Bits 0:3 - Defines the waiting cycles before returning to the normal 32 kHz crystal oscillator."]
    #[inline(always)]
    pub fn xtal32k_return_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:19 - Defines the maximum waiting cycle before restarting the 32 kHz crystal oscillator."]
    #[inline(always)]
    pub fn xtal32k_restart_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0xffff) as u16)
    }
    #[doc = "Bits 20:27 - Defines the maximum waiting period for clock detection. If no clock is detected after this period, the 32 kHz crystal oscillator can be regarded as dead."]
    #[inline(always)]
    pub fn xtal32k_wdt_timeout(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0xff) as u8)
    }
    #[doc = "Bits 28:31 - Defines the maximum allowed restarting period, within which the 32 kHz crystal oscillator can be regarded as stable."]
    #[inline(always)]
    pub fn xtal32k_stable_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Defines the waiting cycles before returning to the normal 32 kHz crystal oscillator."]
    #[inline(always)]
    pub fn xtal32k_return_wait(&mut self) -> crate::FieldWriter<'_, XTAL32K_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, XTAL32K_CONF_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:19 - Defines the maximum waiting cycle before restarting the 32 kHz crystal oscillator."]
    #[inline(always)]
    pub fn xtal32k_restart_wait(&mut self) -> crate::FieldWriter<'_, XTAL32K_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, XTAL32K_CONF_SPEC, 16, u16>>::new(self, 4)
    }
    #[doc = "Bits 20:27 - Defines the maximum waiting period for clock detection. If no clock is detected after this period, the 32 kHz crystal oscillator can be regarded as dead."]
    #[inline(always)]
    pub fn xtal32k_wdt_timeout(&mut self) -> crate::FieldWriter<'_, XTAL32K_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, XTAL32K_CONF_SPEC, 8>>::new(self, 20)
    }
    #[doc = "Bits 28:31 - Defines the maximum allowed restarting period, within which the 32 kHz crystal oscillator can be regarded as stable."]
    #[inline(always)]
    pub fn xtal32k_stable_thres(&mut self) -> crate::FieldWriter<'_, XTAL32K_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, XTAL32K_CONF_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`XTAL32K_CONF` register"]
pub struct XTAL32K_CONF_SPEC;
unsafe impl crate::RegisterSpec for XTAL32K_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0ff0_0000;
}
