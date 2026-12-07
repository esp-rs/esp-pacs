#[doc = "Register `HOST_SLC1HOST_TOKEN_WDATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HOST_SLC1HOST_TOKEN_WDATA` writer"]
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
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn host_slc1host_token0_wd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 16:27"]
    #[inline(always)]
    pub fn host_slc1host_token1_wd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn host_slc1host_token0_wd(
        &mut self,
    ) -> crate::FieldWriter<'_, HOST_SLC1HOST_TOKEN_WDATA_SPEC, 12, u16> {
        <crate::FieldWriter<'_, HOST_SLC1HOST_TOKEN_WDATA_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:27"]
    #[inline(always)]
    pub fn host_slc1host_token1_wd(
        &mut self,
    ) -> crate::FieldWriter<'_, HOST_SLC1HOST_TOKEN_WDATA_SPEC, 12, u16> {
        <crate::FieldWriter<'_, HOST_SLC1HOST_TOKEN_WDATA_SPEC, 12, u16>>::new(self, 16)
    }
}
#[doc = "`HOST_SLC1HOST_TOKEN_WDATA` register"]
pub struct HOST_SLC1HOST_TOKEN_WDATA_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLC1HOST_TOKEN_WDATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
