#[doc = "Register `CACHE_PWR_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_PWR_CTRL` writer"]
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
    pub fn reg_ac_mem_fo(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn reg_ic_mem_fo(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn reg_dc_mem_fo(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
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
    pub fn reg_ac_mem_fo(&mut self) -> crate::FieldWriter<'_, CACHE_PWR_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, CACHE_PWR_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn reg_ic_mem_fo(&mut self) -> crate::FieldWriter<'_, CACHE_PWR_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, CACHE_PWR_CTRL_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn reg_dc_mem_fo(&mut self) -> crate::FieldWriter<'_, CACHE_PWR_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, CACHE_PWR_CTRL_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`CACHE_PWR_CTRL` register"]
pub struct CACHE_PWR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_PWR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
