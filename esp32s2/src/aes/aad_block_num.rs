#[doc = "Register `AAD_BLOCK_NUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AAD_BLOCK_NUM` writer"]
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
    #[doc = "Bits 0:31 - Stores the ADD Block Number for the GCM operation."]
    #[inline(always)]
    pub fn aad_block_num(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Stores the ADD Block Number for the GCM operation."]
    #[inline(always)]
    pub fn aad_block_num(&mut self) -> crate::FieldWriter<'_, AAD_BLOCK_NUM_SPEC, 32, u32> {
        <crate::FieldWriter<'_, AAD_BLOCK_NUM_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`AAD_BLOCK_NUM` register"]
pub struct AAD_BLOCK_NUM_SPEC;
unsafe impl crate::RegisterSpec for AAD_BLOCK_NUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
