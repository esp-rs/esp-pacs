#[doc = "Register `DPA_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPA_CTRL` writer"]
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
    #[doc = "Bits 0:2 - Set the security level of spi mem cryption. 0: Shut off cryption DPA funtion. 1-7: The bigger the number is, the more secure the cryption is. (Note that the performance of cryption will decrease together with this number increasing)"]
    #[inline(always)]
    pub fn crypt_security_level(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - Only available when SPI_CRYPT_SECURITY_LEVEL is not 0. 1: Enable DPA in the calculation that using key 1 or key 2. 0: Enable DPA only in the calculation that using key 1."]
    #[inline(always)]
    pub fn crypt_calc_d_dpa_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1: MSPI XTS DPA clock gate is controlled by SPI_CRYPT_CALC_D_DPA_EN and SPI_CRYPT_SECURITY_LEVEL. 0: Controlled by efuse bits."]
    #[inline(always)]
    pub fn crypt_dpa_select_register(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - 1: shadow core mode for security (against fault injection attack). 0: shadow core mode for performance."]
    #[inline(always)]
    pub fn xts_shadow_for_sec(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Set the security level of spi mem cryption. 0: Shut off cryption DPA funtion. 1-7: The bigger the number is, the more secure the cryption is. (Note that the performance of cryption will decrease together with this number increasing)"]
    #[inline(always)]
    pub fn crypt_security_level(&mut self) -> crate::FieldWriter<'_, DPA_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, DPA_CTRL_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3 - Only available when SPI_CRYPT_SECURITY_LEVEL is not 0. 1: Enable DPA in the calculation that using key 1 or key 2. 0: Enable DPA only in the calculation that using key 1."]
    #[inline(always)]
    pub fn crypt_calc_d_dpa_en(&mut self) -> crate::BitWriter<'_, DPA_CTRL_SPEC> {
        <crate::BitWriter<'_, DPA_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - 1: MSPI XTS DPA clock gate is controlled by SPI_CRYPT_CALC_D_DPA_EN and SPI_CRYPT_SECURITY_LEVEL. 0: Controlled by efuse bits."]
    #[inline(always)]
    pub fn crypt_dpa_select_register(&mut self) -> crate::BitWriter<'_, DPA_CTRL_SPEC> {
        <crate::BitWriter<'_, DPA_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - 1: shadow core mode for security (against fault injection attack). 0: shadow core mode for performance."]
    #[inline(always)]
    pub fn xts_shadow_for_sec(&mut self) -> crate::BitWriter<'_, DPA_CTRL_SPEC> {
        <crate::BitWriter<'_, DPA_CTRL_SPEC>>::new(self, 5)
    }
}
#[doc = "`DPA_CTRL` register"]
pub struct DPA_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DPA_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2f;
}
