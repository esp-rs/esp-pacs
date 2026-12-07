#[doc = "Register `APP_DCACHE_DBUG3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APP_DCACHE_DBUG3` writer"]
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
    #[doc = "Bits 0:8"]
    #[inline(always)]
    pub fn app_mmu_rdata(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:14"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x3f) as u8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_opposite(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_dram1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_irom0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_iram1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_iram0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_drom0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn app_cache_iram0_pid_error(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_opposite(
        &mut self,
    ) -> crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC> {
        <crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_dram1(
        &mut self,
    ) -> crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC> {
        <crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_irom0(
        &mut self,
    ) -> crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC> {
        <crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_iram1(
        &mut self,
    ) -> crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC> {
        <crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_iram0(
        &mut self,
    ) -> crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC> {
        <crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn app_cpu_disabled_cache_ia_drom0(
        &mut self,
    ) -> crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC> {
        <crate::BitWriter<'_, APP_DCACHE_DBUG3_SPEC>>::new(self, 14)
    }
}
#[doc = "`APP_DCACHE_DBUG3` register"]
pub struct APP_DCACHE_DBUG3_SPEC;
unsafe impl crate::RegisterSpec for APP_DCACHE_DBUG3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
