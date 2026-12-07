#[doc = "Register `SERIAL_EP_TIMEOUT0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SERIAL_EP_TIMEOUT0` writer"]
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
    #[doc = "Bit 0 - USB serial out ep timeout enable. When a timeout event occurs, serial out ep buffer is automatically cleared and reg_serial_timeout_status is asserted."]
    #[inline(always)]
    pub fn serial_timeout_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Serial out ep triggers a timeout event."]
    #[inline(always)]
    pub fn serial_timeout_status(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - USB serial out ep timeout enable. When a timeout event occurs, serial out ep buffer is automatically cleared and reg_serial_timeout_status is asserted."]
    #[inline(always)]
    pub fn serial_timeout_en(&mut self) -> crate::BitWriter<'_, SERIAL_EP_TIMEOUT0_SPEC> {
        <crate::BitWriter<'_, SERIAL_EP_TIMEOUT0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Serial out ep triggers a timeout event."]
    #[inline(always)]
    pub fn serial_timeout_status(&mut self) -> crate::BitWriter<'_, SERIAL_EP_TIMEOUT0_SPEC> {
        <crate::BitWriter<'_, SERIAL_EP_TIMEOUT0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to clear reg_serial_timeout_status."]
    #[inline(always)]
    pub fn serial_timeout_status_clr(&mut self) -> crate::BitWriter<'_, SERIAL_EP_TIMEOUT0_SPEC> {
        <crate::BitWriter<'_, SERIAL_EP_TIMEOUT0_SPEC>>::new(self, 2)
    }
}
#[doc = "`SERIAL_EP_TIMEOUT0` register"]
pub struct SERIAL_EP_TIMEOUT0_SPEC;
unsafe impl crate::RegisterSpec for SERIAL_EP_TIMEOUT0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
