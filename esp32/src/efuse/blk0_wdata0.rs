#[doc = "Register `BLK0_WDATA0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLK0_WDATA0` writer"]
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn wr_dis(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn rd_dis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:26"]
    #[inline(always)]
    pub fn flash_crypt_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn wr_dis(&mut self) -> crate::FieldWriter<'_, BLK0_WDATA0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, BLK0_WDATA0_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn rd_dis(&mut self) -> crate::FieldWriter<'_, BLK0_WDATA0_SPEC, 4> {
        <crate::FieldWriter<'_, BLK0_WDATA0_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bits 20:26"]
    #[inline(always)]
    pub fn flash_crypt_cnt(&mut self) -> crate::FieldWriter<'_, BLK0_WDATA0_SPEC, 7> {
        <crate::FieldWriter<'_, BLK0_WDATA0_SPEC, 7>>::new(self, 20)
    }
}
#[doc = "`BLK0_WDATA0` register"]
pub struct BLK0_WDATA0_SPEC;
unsafe impl crate::RegisterSpec for BLK0_WDATA0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
