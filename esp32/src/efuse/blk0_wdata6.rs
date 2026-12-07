#[doc = "Register `BLK0_WDATA6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLK0_WDATA6` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn coding_scheme(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn console_debug_disable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn disable_sdio_host(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn abs_done_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn abs_done_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn disable_jtag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn disable_dl_encrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn disable_dl_decrypt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn disable_dl_cache(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn key_status(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn coding_scheme(&mut self) -> crate::FieldWriter<'_, BLK0_WDATA6_SPEC, 2> {
        <crate::FieldWriter<'_, BLK0_WDATA6_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn console_debug_disable(&mut self) -> crate::BitWriter<'_, BLK0_WDATA6_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA6_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn disable_sdio_host(&mut self) -> crate::BitWriter<'_, BLK0_WDATA6_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA6_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn abs_done_0(&mut self) -> crate::BitWriter<'_, BLK0_WDATA6_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA6_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn abs_done_1(&mut self) -> crate::BitWriter<'_, BLK0_WDATA6_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA6_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn disable_jtag(&mut self) -> crate::BitWriter<'_, BLK0_WDATA6_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA6_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn disable_dl_encrypt(&mut self) -> crate::BitWriter<'_, BLK0_WDATA6_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA6_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn disable_dl_decrypt(&mut self) -> crate::BitWriter<'_, BLK0_WDATA6_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA6_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn disable_dl_cache(&mut self) -> crate::BitWriter<'_, BLK0_WDATA6_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA6_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn key_status(&mut self) -> crate::BitWriter<'_, BLK0_WDATA6_SPEC> {
        <crate::BitWriter<'_, BLK0_WDATA6_SPEC>>::new(self, 10)
    }
}
#[doc = "`BLK0_WDATA6` register"]
pub struct BLK0_WDATA6_SPEC;
unsafe impl crate::RegisterSpec for BLK0_WDATA6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
