#[doc = "Register `SERIAL_EP_TIMEOUT1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SERIAL_EP_TIMEOUT1` writer"]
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
    #[doc = "Bits 0:31 - USB serial out ep timeout max threshold value, indicates the maximum time that waiting for ESP to take away data in memory. This value is in steps of 20.83ns."]
    #[inline(always)]
    pub fn serial_timeout_max(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - USB serial out ep timeout max threshold value, indicates the maximum time that waiting for ESP to take away data in memory. This value is in steps of 20.83ns."]
    #[inline(always)]
    pub fn serial_timeout_max(
        &mut self,
    ) -> crate::FieldWriter<'_, SERIAL_EP_TIMEOUT1_SPEC, 32, u32> {
        <crate::FieldWriter<'_, SERIAL_EP_TIMEOUT1_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`SERIAL_EP_TIMEOUT1` register"]
pub struct SERIAL_EP_TIMEOUT1_SPEC;
unsafe impl crate::RegisterSpec for SERIAL_EP_TIMEOUT1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0049_4100;
}
