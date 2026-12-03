#[doc = "Register `CPU_SW_STALL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_SW_STALL` writer"]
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
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn hpcore1_sw_stall_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn hpcore0_sw_stall_code(&self) -> crate::FieldReader {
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
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn hpcore1_sw_stall_code(&mut self) -> crate::FieldWriter<'_, CPU_SW_STALL_SPEC, 8> {
        <crate::FieldWriter<'_, CPU_SW_STALL_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn hpcore0_sw_stall_code(&mut self) -> crate::FieldWriter<'_, CPU_SW_STALL_SPEC, 8> {
        <crate::FieldWriter<'_, CPU_SW_STALL_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`CPU_SW_STALL` register"]
pub struct CPU_SW_STALL_SPEC;
unsafe impl crate::RegisterSpec for CPU_SW_STALL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
