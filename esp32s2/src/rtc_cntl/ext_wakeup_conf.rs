#[doc = "Register `EXT_WAKEUP_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_WAKEUP_CONF` writer"]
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
    #[doc = "Bit 29 - Set this bit to enable the GPIO wakeup event filter."]
    #[inline(always)]
    pub fn gpio_wakeup_filter(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - 0: external wakeup 0 at low level 1: external wakeup 0 at high level"]
    #[inline(always)]
    pub fn ext_wakeup0_lv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 0: external wakeup 1 at low level 1: external wakeup 1 at high level"]
    #[inline(always)]
    pub fn ext_wakeup1_lv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 29 - Set this bit to enable the GPIO wakeup event filter."]
    #[inline(always)]
    pub fn gpio_wakeup_filter(&mut self) -> crate::BitWriter<'_, EXT_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_WAKEUP_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - 0: external wakeup 0 at low level 1: external wakeup 0 at high level"]
    #[inline(always)]
    pub fn ext_wakeup0_lv(&mut self) -> crate::BitWriter<'_, EXT_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_WAKEUP_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 0: external wakeup 1 at low level 1: external wakeup 1 at high level"]
    #[inline(always)]
    pub fn ext_wakeup1_lv(&mut self) -> crate::BitWriter<'_, EXT_WAKEUP_CONF_SPEC> {
        <crate::BitWriter<'_, EXT_WAKEUP_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`EXT_WAKEUP_CONF` register"]
pub struct EXT_WAKEUP_CONF_SPEC;
unsafe impl crate::RegisterSpec for EXT_WAKEUP_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
