#[doc = "Register `TSF_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TSF_CTRL` writer"]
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
    #[doc = "Bits 0:3 - Bit n latches the TSF counter of interface n into TSF_TIME for reading. Cleared again after the read."]
    #[inline(always)]
    pub fn latch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Bit n loads the TSF counter of interface n from TSF_LOAD."]
    #[inline(always)]
    pub fn load(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Bit n loads the TBTT start time of interface n from TBTT_START."]
    #[inline(always)]
    pub fn load_tbtt_start(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Bit n latches the TSF counter of interface n into TSF_TIME for reading. Cleared again after the read."]
    #[inline(always)]
    pub fn latch(&mut self) -> crate::FieldWriter<'_, TSF_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, TSF_CTRL_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Bit n loads the TSF counter of interface n from TSF_LOAD."]
    #[inline(always)]
    pub fn load(&mut self) -> crate::FieldWriter<'_, TSF_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, TSF_CTRL_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - Bit n loads the TBTT start time of interface n from TBTT_START."]
    #[inline(always)]
    pub fn load_tbtt_start(&mut self) -> crate::FieldWriter<'_, TSF_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, TSF_CTRL_SPEC, 4>>::new(self, 8)
    }
}
#[doc = "`TSF_CTRL` register"]
pub struct TSF_CTRL_SPEC;
unsafe impl crate::RegisterSpec for TSF_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
