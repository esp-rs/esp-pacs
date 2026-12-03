#[doc = "Register `ERR_NORM_ERR_FD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:15 - Represents the number of error in the nominal bit time."]
    #[inline(always)]
    pub fn err_norm_val(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Represents the number of error in the data bit time."]
    #[inline(always)]
    pub fn err_fd_val(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`ERR_NORM_ERR_FD` register"]
pub struct ERR_NORM_ERR_FD_SPEC;
unsafe impl crate::RegisterSpec for ERR_NORM_ERR_FD_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
