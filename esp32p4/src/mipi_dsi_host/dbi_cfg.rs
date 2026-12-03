#[doc = "Register `DBI_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DBI_CFG` writer"]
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
    #[doc = "Bits 0:3 - NA"]
    #[inline(always)]
    pub fn in_dbi_conf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - NA"]
    #[inline(always)]
    pub fn out_dbi_conf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 16:17 - NA"]
    #[inline(always)]
    pub fn lut_size_conf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - NA"]
    #[inline(always)]
    pub fn in_dbi_conf(&mut self) -> crate::FieldWriter<'_, DBI_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, DBI_CFG_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 8:11 - NA"]
    #[inline(always)]
    pub fn out_dbi_conf(&mut self) -> crate::FieldWriter<'_, DBI_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, DBI_CFG_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 16:17 - NA"]
    #[inline(always)]
    pub fn lut_size_conf(&mut self) -> crate::FieldWriter<'_, DBI_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, DBI_CFG_SPEC, 2>>::new(self, 16)
    }
}
#[doc = "`DBI_CFG` register"]
pub struct DBI_CFG_SPEC;
unsafe impl crate::RegisterSpec for DBI_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
