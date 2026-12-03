#[doc = "Register `A_SYS_MB_RES` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `A_SYS_MB_RES` writer"]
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
    #[doc = "Bits 0:6 - Configures video A vertical MB resolution."]
    #[inline(always)]
    pub fn a_sys_total_mb_y(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:13 - Configures video A horizontal MB resolution."]
    #[inline(always)]
    pub fn a_sys_total_mb_x(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - Configures video A vertical MB resolution."]
    #[inline(always)]
    pub fn a_sys_total_mb_y(&mut self) -> crate::FieldWriter<'_, A_SYS_MB_RES_SPEC, 7> {
        <crate::FieldWriter<'_, A_SYS_MB_RES_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:13 - Configures video A horizontal MB resolution."]
    #[inline(always)]
    pub fn a_sys_total_mb_x(&mut self) -> crate::FieldWriter<'_, A_SYS_MB_RES_SPEC, 7> {
        <crate::FieldWriter<'_, A_SYS_MB_RES_SPEC, 7>>::new(self, 7)
    }
}
#[doc = "`A_SYS_MB_RES` register"]
pub struct A_SYS_MB_RES_SPEC;
unsafe impl crate::RegisterSpec for A_SYS_MB_RES_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
