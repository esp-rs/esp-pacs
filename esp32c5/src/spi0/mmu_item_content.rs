#[doc = "Register `MMU_ITEM_CONTENT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MMU_ITEM_CONTENT` writer"]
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
    #[doc = "Bits 0:8 - Physical page number"]
    #[inline(always)]
    pub fn paddr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9 - Map to SPIRAM/PSRAM when set (flash when clear)"]
    #[inline(always)]
    pub fn access_spiram(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Entry is valid when set"]
    #[inline(always)]
    pub fn valid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Decrypt via flash encryption when set"]
    #[inline(always)]
    pub fn sensitive(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - Physical page number"]
    #[inline(always)]
    pub fn paddr(&mut self) -> crate::FieldWriter<'_, MMU_ITEM_CONTENT_SPEC, 9, u16> {
        <crate::FieldWriter<'_, MMU_ITEM_CONTENT_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bit 9 - Map to SPIRAM/PSRAM when set (flash when clear)"]
    #[inline(always)]
    pub fn access_spiram(&mut self) -> crate::BitWriter<'_, MMU_ITEM_CONTENT_SPEC> {
        <crate::BitWriter<'_, MMU_ITEM_CONTENT_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Entry is valid when set"]
    #[inline(always)]
    pub fn valid(&mut self) -> crate::BitWriter<'_, MMU_ITEM_CONTENT_SPEC> {
        <crate::BitWriter<'_, MMU_ITEM_CONTENT_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Decrypt via flash encryption when set"]
    #[inline(always)]
    pub fn sensitive(&mut self) -> crate::BitWriter<'_, MMU_ITEM_CONTENT_SPEC> {
        <crate::BitWriter<'_, MMU_ITEM_CONTENT_SPEC>>::new(self, 11)
    }
}
#[doc = "`MMU_ITEM_CONTENT` register"]
pub struct MMU_ITEM_CONTENT_SPEC;
unsafe impl crate::RegisterSpec for MMU_ITEM_CONTENT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
