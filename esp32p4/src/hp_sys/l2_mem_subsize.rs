#[doc = "Register `L2_MEM_SUBSIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_MEM_SUBSIZE` writer"]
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
    #[doc = "Bits 0:1 - l2mem sub block size 00=>32 01=>64 10=>128 11=>256"]
    #[inline(always)]
    pub fn reg_l2_mem_sub_blksize(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - l2mem sub block size 00=>32 01=>64 10=>128 11=>256"]
    #[inline(always)]
    pub fn reg_l2_mem_sub_blksize(&mut self) -> crate::FieldWriter<'_, L2_MEM_SUBSIZE_SPEC, 2> {
        <crate::FieldWriter<'_, L2_MEM_SUBSIZE_SPEC, 2>>::new(self, 0)
    }
}
#[doc = "`L2_MEM_SUBSIZE` register"]
pub struct L2_MEM_SUBSIZE_SPEC;
unsafe impl crate::RegisterSpec for L2_MEM_SUBSIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
