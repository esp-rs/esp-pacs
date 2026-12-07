#[doc = "Register `LOCK_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOCK_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable lock operation. It will be cleared by hardware after the locking operation is done.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn lock_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to enable unlock operation. It will be cleared by hardware after the unlocking operation is done.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn unlock_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents whether the unlocking or the locking operation is finished.\\\\ 0: Not finished\\\\ 1: Finished\\\\"]
    #[inline(always)]
    pub fn lock_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:6 - The bit is used to set the gid of cache lock/unlock."]
    #[inline(always)]
    pub fn lock_rgid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable lock operation. It will be cleared by hardware after the locking operation is done.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn lock_ena(&mut self) -> crate::BitWriter<'_, LOCK_CTRL_SPEC> {
        <crate::BitWriter<'_, LOCK_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to enable unlock operation. It will be cleared by hardware after the unlocking operation is done.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn unlock_ena(&mut self) -> crate::BitWriter<'_, LOCK_CTRL_SPEC> {
        <crate::BitWriter<'_, LOCK_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 3:6 - The bit is used to set the gid of cache lock/unlock."]
    #[inline(always)]
    pub fn lock_rgid(&mut self) -> crate::FieldWriter<'_, LOCK_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, LOCK_CTRL_SPEC, 4>>::new(self, 3)
    }
}
#[doc = "`LOCK_CTRL` register"]
pub struct LOCK_CTRL_SPEC;
unsafe impl crate::RegisterSpec for LOCK_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
