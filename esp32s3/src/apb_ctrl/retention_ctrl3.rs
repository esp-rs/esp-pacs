#[doc = "Register `RETENTION_CTRL3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RETENTION_CTRL3` writer"]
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
    #[doc = "Bits 4:12 - ******* Description ***********"]
    #[inline(always)]
    pub fn ret_dcache_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0x01ff) as u16)
    }
    #[doc = "Bits 13:21 - ******* Description ***********"]
    #[inline(always)]
    pub fn ret_dcache_vld_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 13) & 0x01ff) as u16)
    }
    #[doc = "Bits 22:30 - ******* Description ***********"]
    #[inline(always)]
    pub fn ret_dcache_start_point(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 22) & 0x01ff) as u16)
    }
    #[doc = "Bit 31 - ******* Description ***********"]
    #[inline(always)]
    pub fn ret_dcache_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 4:12 - ******* Description ***********"]
    #[inline(always)]
    pub fn ret_dcache_size(&mut self) -> crate::FieldWriter<'_, RETENTION_CTRL3_SPEC, 9, u16> {
        <crate::FieldWriter<'_, RETENTION_CTRL3_SPEC, 9, u16>>::new(self, 4)
    }
    #[doc = "Bits 13:21 - ******* Description ***********"]
    #[inline(always)]
    pub fn ret_dcache_vld_size(&mut self) -> crate::FieldWriter<'_, RETENTION_CTRL3_SPEC, 9, u16> {
        <crate::FieldWriter<'_, RETENTION_CTRL3_SPEC, 9, u16>>::new(self, 13)
    }
    #[doc = "Bits 22:30 - ******* Description ***********"]
    #[inline(always)]
    pub fn ret_dcache_start_point(
        &mut self,
    ) -> crate::FieldWriter<'_, RETENTION_CTRL3_SPEC, 9, u16> {
        <crate::FieldWriter<'_, RETENTION_CTRL3_SPEC, 9, u16>>::new(self, 22)
    }
    #[doc = "Bit 31 - ******* Description ***********"]
    #[inline(always)]
    pub fn ret_dcache_enable(&mut self) -> crate::BitWriter<'_, RETENTION_CTRL3_SPEC> {
        <crate::BitWriter<'_, RETENTION_CTRL3_SPEC>>::new(self, 31)
    }
}
#[doc = "`RETENTION_CTRL3` register"]
pub struct RETENTION_CTRL3_SPEC;
unsafe impl crate::RegisterSpec for RETENTION_CTRL3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x003f_fff0;
}
