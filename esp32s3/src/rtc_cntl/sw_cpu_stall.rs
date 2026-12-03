#[doc = "Register `SW_CPU_STALL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SW_CPU_STALL` writer"]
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
    #[doc = "Bits 20:25 - {reg_sw_stall_appcpu_c1\\[5:0\\], reg_sw_stall_appcpu_c0\\[1:0\\]} == 0x86 will stall APP CPU"]
    #[inline(always)]
    pub fn sw_stall_appcpu_c1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x3f) as u8)
    }
    #[doc = "Bits 26:31 - {reg_sw_stall_appcpu_c1\\[5:0\\], reg_sw_stall_appcpu_c0\\[1:0\\]} == 0x86 will stall APP CPU"]
    #[inline(always)]
    pub fn sw_stall_procpu_c1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 20:25 - {reg_sw_stall_appcpu_c1\\[5:0\\], reg_sw_stall_appcpu_c0\\[1:0\\]} == 0x86 will stall APP CPU"]
    #[inline(always)]
    pub fn sw_stall_appcpu_c1(&mut self) -> crate::FieldWriter<'_, SW_CPU_STALL_SPEC, 6> {
        <crate::FieldWriter<'_, SW_CPU_STALL_SPEC, 6>>::new(self, 20)
    }
    #[doc = "Bits 26:31 - {reg_sw_stall_appcpu_c1\\[5:0\\], reg_sw_stall_appcpu_c0\\[1:0\\]} == 0x86 will stall APP CPU"]
    #[inline(always)]
    pub fn sw_stall_procpu_c1(&mut self) -> crate::FieldWriter<'_, SW_CPU_STALL_SPEC, 6> {
        <crate::FieldWriter<'_, SW_CPU_STALL_SPEC, 6>>::new(self, 26)
    }
}
#[doc = "`SW_CPU_STALL` register"]
pub struct SW_CPU_STALL_SPEC;
unsafe impl crate::RegisterSpec for SW_CPU_STALL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
