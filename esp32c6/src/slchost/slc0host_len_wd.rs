#[doc = "Register `SLC0HOST_LEN_WD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLC0HOST_LEN_WD` writer"]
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
    #[doc = "Bits 0:31 - *******Description***********"]
    #[inline(always)]
    pub fn slc0host_len_wd(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - *******Description***********"]
    #[inline(always)]
    pub fn slc0host_len_wd(&mut self) -> crate::FieldWriter<'_, SLC0HOST_LEN_WD_SPEC, 32, u32> {
        <crate::FieldWriter<'_, SLC0HOST_LEN_WD_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`SLC0HOST_LEN_WD` register"]
pub struct SLC0HOST_LEN_WD_SPEC;
unsafe impl crate::RegisterSpec for SLC0HOST_LEN_WD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
