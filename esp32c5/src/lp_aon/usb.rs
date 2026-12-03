#[doc = "Register `USB` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `USB` writer"]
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
    #[doc = "Bit 31 - bypass usb reset from hp system reset event 1: bypass 0: no operation"]
    #[inline(always)]
    pub fn reset_disable(&self) -> crate::BitReader {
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
    #[doc = "Bit 31 - bypass usb reset from hp system reset event 1: bypass 0: no operation"]
    #[inline(always)]
    pub fn reset_disable(&mut self) -> crate::BitWriter<'_, USB_SPEC> {
        <crate::BitWriter<'_, USB_SPEC>>::new(self, 31)
    }
}
#[doc = "`USB` register"]
pub struct USB_SPEC;
unsafe impl crate::RegisterSpec for USB_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
