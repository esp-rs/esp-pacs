#[doc = "Register `BLK0_WDATA3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLK0_WDATA3` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn disable_app_cpu(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn disable_bt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn chip_package_4bit(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn dis_cache(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:8"]
    #[inline(always)]
    pub fn spi_pad_config_hd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bits 9:11"]
    #[inline(always)]
    pub fn chip_package(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn chip_cpu_freq_low(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn chip_cpu_freq_rated(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn blk3_part_reserve(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn chip_ver_rev1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn reserve_0_112(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 9:11"]
    #[inline(always)]
    pub fn chip_package(&mut self) -> crate::FieldWriter<'_, BLK0_WDATA3_SPEC, 3> {
        <crate::FieldWriter<'_, BLK0_WDATA3_SPEC, 3>>::new(self, 9)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn chip_cpu_freq_low(&mut self) -> crate::BitWriter<'_, BLK0_WDATA3_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA3_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn chip_cpu_freq_rated(&mut self) -> crate::BitWriter<'_, BLK0_WDATA3_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA3_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn blk3_part_reserve(&mut self) -> crate::BitWriter<'_, BLK0_WDATA3_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA3_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn chip_ver_rev1(&mut self) -> crate::BitWriter<'_, BLK0_WDATA3_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA3_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn reserve_0_112(&mut self) -> crate::FieldWriter<'_, BLK0_WDATA3_SPEC, 16, u16> {
        <crate::FieldWriter<'_, BLK0_WDATA3_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`BLK0_WDATA3` register"]
pub struct BLK0_WDATA3_SPEC;
unsafe impl crate::RegisterSpec for BLK0_WDATA3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
