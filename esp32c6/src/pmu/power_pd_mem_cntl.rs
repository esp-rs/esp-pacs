#[doc = "Register `POWER_PD_MEM_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_PD_MEM_CNTL` writer"]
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
    pub fn force_hp_mem_iso(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - need_des"]
    #[inline(always)]
    pub fn force_hp_mem_pd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - need_des"]
    #[inline(always)]
    pub fn force_hp_mem_no_iso(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - need_des"]
    #[inline(always)]
    pub fn force_hp_mem_pu(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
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
    pub fn force_hp_mem_iso(&mut self) -> crate::FieldWriter<'_, POWER_PD_MEM_CNTL_SPEC, 4> {
        <crate::FieldWriter<'_, POWER_PD_MEM_CNTL_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - need_des"]
    #[inline(always)]
    pub fn force_hp_mem_pd(&mut self) -> crate::FieldWriter<'_, POWER_PD_MEM_CNTL_SPEC, 4> {
        <crate::FieldWriter<'_, POWER_PD_MEM_CNTL_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 24:27 - need_des"]
    #[inline(always)]
    pub fn force_hp_mem_no_iso(&mut self) -> crate::FieldWriter<'_, POWER_PD_MEM_CNTL_SPEC, 4> {
        <crate::FieldWriter<'_, POWER_PD_MEM_CNTL_SPEC, 4>>::new(self, 24)
    }
    #[doc = "Bits 28:31 - need_des"]
    #[inline(always)]
    pub fn force_hp_mem_pu(&mut self) -> crate::FieldWriter<'_, POWER_PD_MEM_CNTL_SPEC, 4> {
        <crate::FieldWriter<'_, POWER_PD_MEM_CNTL_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`POWER_PD_MEM_CNTL` register"]
pub struct POWER_PD_MEM_CNTL_SPEC;
unsafe impl crate::RegisterSpec for POWER_PD_MEM_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff00_0000;
}
