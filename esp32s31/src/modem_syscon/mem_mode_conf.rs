#[doc = "Register `MEM_MODE_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_MODE_CONF` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn modem_rf1_mem_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn modem_rf2_mem_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn modem_rf1_mem_sel(&mut self) -> crate::FieldWriter<'_, MEM_MODE_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, MEM_MODE_CONF_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn modem_rf2_mem_sel(&mut self) -> crate::FieldWriter<'_, MEM_MODE_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, MEM_MODE_CONF_SPEC, 4>>::new(self, 4)
    }
}
#[doc = "`MEM_MODE_CONF` register"]
pub struct MEM_MODE_CONF_SPEC;
unsafe impl crate::RegisterSpec for MEM_MODE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x44;
}
