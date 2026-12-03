#[doc = "Register `PRIVILEGE_MODE_SEL_LOCK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRIVILEGE_MODE_SEL_LOCK` writer"]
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
    #[doc = "Bit 0 - privilege_mode_sel_lock"]
    #[inline(always)]
    pub fn privilege_mode_sel_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - privilege_mode_sel_lock"]
    #[inline(always)]
    pub fn privilege_mode_sel_lock(
        &mut self,
    ) -> crate::BitWriter<'_, PRIVILEGE_MODE_SEL_LOCK_SPEC> {
        <crate::BitWriter<'_, PRIVILEGE_MODE_SEL_LOCK_SPEC>>::new(self, 0)
    }
}
#[doc = "`PRIVILEGE_MODE_SEL_LOCK` register"]
pub struct PRIVILEGE_MODE_SEL_LOCK_SPEC;
unsafe impl crate::RegisterSpec for PRIVILEGE_MODE_SEL_LOCK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
