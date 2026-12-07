#[doc = "Register `CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL` writer"]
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
    #[doc = "Bits 0:1 - If set to non-0, will request an event. Once requested, STATUS.EVENT and EVDET will show the status as it progresses. Once completed, the field will automatically return to 0. Once non-0, only 0 can be written(to cancel) until done. 0: Normal mode. If set to 0 after was a non-0 value, will cancel if not already in flight. 1: start an IBI. This will try to push through an IBI on the bus. If data associate with the IBI, it will be drawn from the IBIDATA field. Note that if Time control is enabled, this will include anytime control related bytes further, the IBIDATA byte will have bit7 set to 1."]
    #[inline(always)]
    pub fn slv_event(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 3 - reserved"]
    #[inline(always)]
    pub fn extdata(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - Index of Dynamic Address that IBI is for. This is 0 for the main or base Dynamic Address, or can be any valid index."]
    #[inline(always)]
    pub fn mapidx(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:15 - Data byte to go with an IBI, if enabled for it. If enabled (was in BCR), then it is required."]
    #[inline(always)]
    pub fn ibidata(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:19 - Should be set to the pending interrupt that GETSTATUS CCC will return. This should be maintained by the application if used and configured, as the Master will read this. If not configured, the GETSTATUS field will return 1 if an IBI is pending, and 0 otherwise."]
    #[inline(always)]
    pub fn pendint(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:21 - NA"]
    #[inline(always)]
    pub fn actstate(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 24:31 - NA"]
    #[inline(always)]
    pub fn vendinfo(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:1 - If set to non-0, will request an event. Once requested, STATUS.EVENT and EVDET will show the status as it progresses. Once completed, the field will automatically return to 0. Once non-0, only 0 can be written(to cancel) until done. 0: Normal mode. If set to 0 after was a non-0 value, will cancel if not already in flight. 1: start an IBI. This will try to push through an IBI on the bus. If data associate with the IBI, it will be drawn from the IBIDATA field. Note that if Time control is enabled, this will include anytime control related bytes further, the IBIDATA byte will have bit7 set to 1."]
    #[inline(always)]
    pub fn slv_event(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 3 - reserved"]
    #[inline(always)]
    pub fn extdata(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:7 - Index of Dynamic Address that IBI is for. This is 0 for the main or base Dynamic Address, or can be any valid index."]
    #[inline(always)]
    pub fn mapidx(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, CTRL_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:15 - Data byte to go with an IBI, if enabled for it. If enabled (was in BCR), then it is required."]
    #[inline(always)]
    pub fn ibidata(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, CTRL_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:19 - Should be set to the pending interrupt that GETSTATUS CCC will return. This should be maintained by the application if used and configured, as the Master will read this. If not configured, the GETSTATUS field will return 1 if an IBI is pending, and 0 otherwise."]
    #[inline(always)]
    pub fn pendint(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, CTRL_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bits 20:21 - NA"]
    #[inline(always)]
    pub fn actstate(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bits 24:31 - NA"]
    #[inline(always)]
    pub fn vendinfo(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, CTRL_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`CTRL` register"]
pub struct CTRL_SPEC;
unsafe impl crate::RegisterSpec for CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
