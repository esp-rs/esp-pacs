#[doc = "Register `TOUCH_APPROACH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_APPROACH` writer"]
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
    #[doc = "Bits 24:31 - Set the total measurement times for the pads in proximity mode. Range: 0 – 255."]
    #[inline(always)]
    pub fn meas_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 23 - Clear touch sleep channel."]
    #[inline(always)]
    pub fn touch_slp_channel_clr(&mut self) -> crate::BitWriter<'_, TOUCH_APPROACH_SPEC> {
        <crate::BitWriter<'_, TOUCH_APPROACH_SPEC>>::new(self, 23)
    }
    #[doc = "Bits 24:31 - Set the total measurement times for the pads in proximity mode. Range: 0 – 255."]
    #[inline(always)]
    pub fn meas_time(&mut self) -> crate::FieldWriter<'_, TOUCH_APPROACH_SPEC, 8> {
        <crate::FieldWriter<'_, TOUCH_APPROACH_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`TOUCH_APPROACH` register"]
pub struct TOUCH_APPROACH_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_APPROACH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x5000_0000;
}
