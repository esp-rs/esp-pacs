#[doc = "Register `RESYNC_PROLONGED` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RESYNC_PROLONGED` writer"]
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
    #[doc = "Bits 0:23 - Configures the threshold for synchronization counter"]
    #[inline(always)]
    pub fn resync_prolonged(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 24:25 - Configures the synchronization mode: \\\\0: Disable the synchronization counter \\\\1: Invalid \\\\2: Synchronization counter counts by packet \\\\3: Synchronization counter counts by cycle\\\\"]
    #[inline(always)]
    pub fn resync_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:23 - Configures the threshold for synchronization counter"]
    #[inline(always)]
    pub fn resync_prolonged(&mut self) -> crate::FieldWriter<'_, RESYNC_PROLONGED_SPEC, 24, u32> {
        <crate::FieldWriter<'_, RESYNC_PROLONGED_SPEC, 24, u32>>::new(self, 0)
    }
    #[doc = "Bits 24:25 - Configures the synchronization mode: \\\\0: Disable the synchronization counter \\\\1: Invalid \\\\2: Synchronization counter counts by packet \\\\3: Synchronization counter counts by cycle\\\\"]
    #[inline(always)]
    pub fn resync_mode(&mut self) -> crate::FieldWriter<'_, RESYNC_PROLONGED_SPEC, 2> {
        <crate::FieldWriter<'_, RESYNC_PROLONGED_SPEC, 2>>::new(self, 24)
    }
}
#[doc = "`RESYNC_PROLONGED` register"]
pub struct RESYNC_PROLONGED_SPEC;
unsafe impl crate::RegisterSpec for RESYNC_PROLONGED_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x80;
}
