#[doc = "Register `SYNC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYNC_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable the invalidation operation. Hardware will clear it once the operation has finished.\\\\Please note that this field, along with the other fields (CLEAN_ENA, WRITEBACK_ENA, WRITEBACK_INVALIDATE_ENA), is mutually exclusive. In other words, only one of these fields can be set to 1 at any given time. \\\\"]
    #[inline(always)]
    pub fn invalidate_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to enable the clean operation. Hardware will clear it once the operation has finished.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn clean_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether to enable the write-back operation. Hardware will clear it once the operation has finished.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn writeback_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether to enable the write-back invalidation operation. Hardware will clear it once the operation has finished.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn writeback_invalidate_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Indicates whether the synchronization operation has finished.\\\\1: Finished\\\\"]
    #[inline(always)]
    pub fn sync_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:8 - Configures the gid of cache sync operation (invalidate, clean, writeback, writeback_invalidate)"]
    #[inline(always)]
    pub fn sync_rgid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable the invalidation operation. Hardware will clear it once the operation has finished.\\\\Please note that this field, along with the other fields (CLEAN_ENA, WRITEBACK_ENA, WRITEBACK_INVALIDATE_ENA), is mutually exclusive. In other words, only one of these fields can be set to 1 at any given time. \\\\"]
    #[inline(always)]
    pub fn invalidate_ena(&mut self) -> crate::BitWriter<'_, SYNC_CTRL_SPEC> {
        <crate::BitWriter<'_, SYNC_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to enable the clean operation. Hardware will clear it once the operation has finished.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn clean_ena(&mut self) -> crate::BitWriter<'_, SYNC_CTRL_SPEC> {
        <crate::BitWriter<'_, SYNC_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether to enable the write-back operation. Hardware will clear it once the operation has finished.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn writeback_ena(&mut self) -> crate::BitWriter<'_, SYNC_CTRL_SPEC> {
        <crate::BitWriter<'_, SYNC_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether to enable the write-back invalidation operation. Hardware will clear it once the operation has finished.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn writeback_invalidate_ena(&mut self) -> crate::BitWriter<'_, SYNC_CTRL_SPEC> {
        <crate::BitWriter<'_, SYNC_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 5:8 - Configures the gid of cache sync operation (invalidate, clean, writeback, writeback_invalidate)"]
    #[inline(always)]
    pub fn sync_rgid(&mut self) -> crate::FieldWriter<'_, SYNC_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, SYNC_CTRL_SPEC, 4>>::new(self, 5)
    }
}
#[doc = "`SYNC_CTRL` register"]
pub struct SYNC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SYNC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
