#[doc = "Register `MEM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_CONF` writer"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn modem_mem_wp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn modem_mem_wa(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn modem_mem_ra(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn modem_mem_rm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn modem_mem_wp(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn modem_mem_wa(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn modem_mem_ra(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn modem_mem_rm(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 4>>::new(self, 8)
    }
}
#[doc = "`MEM_CONF` register"]
pub struct MEM_CONF_SPEC;
unsafe impl crate::RegisterSpec for MEM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0228;
}
