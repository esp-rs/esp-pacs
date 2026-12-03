#[doc = "Register `HP_CK_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_CK_CNTL` writer"]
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn modify_icg_cntl_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn switch_icg_cntl_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn modify_icg_cntl_wait(&mut self) -> crate::FieldWriter<'_, HP_CK_CNTL_SPEC, 8> {
        <crate::FieldWriter<'_, HP_CK_CNTL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn switch_icg_cntl_wait(&mut self) -> crate::FieldWriter<'_, HP_CK_CNTL_SPEC, 8> {
        <crate::FieldWriter<'_, HP_CK_CNTL_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`HP_CK_CNTL` register"]
pub struct HP_CK_CNTL_SPEC;
unsafe impl crate::RegisterSpec for HP_CK_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0a0a;
}
