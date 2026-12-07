#[doc = "Register `BACKUP_WAIT_TARGET` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BACKUP_WAIT_TARGET` writer"]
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
    #[doc = "Bits 0:3 - need_des"]
    #[inline(always)]
    pub fn backup_wait_target(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - need_des"]
    #[inline(always)]
    pub fn backup_wait_target(&mut self) -> crate::FieldWriter<'_, BACKUP_WAIT_TARGET_SPEC, 4> {
        <crate::FieldWriter<'_, BACKUP_WAIT_TARGET_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`BACKUP_WAIT_TARGET` register"]
pub struct BACKUP_WAIT_TARGET_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_WAIT_TARGET_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f;
}
