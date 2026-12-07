#[doc = "Register `MEM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_CONF` writer"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn dc_mem_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn dc_mem_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn agc_mem_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn agc_mem_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn pbus_mem_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pbus_mem_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn bc_mem_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn bc_mem_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn i2c_mst_mem_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn i2c_mst_mem_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:22"]
    #[inline(always)]
    pub fn chan_freq_mem_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn chan_freq_mem_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:26"]
    #[inline(always)]
    pub fn cfr_mem_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn cfr_mem_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn dc_mem_mode(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn dc_mem_force(&mut self) -> crate::BitWriter<'_, MEM_CONF_SPEC> {
        <crate::BitWriter<'_, MEM_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn agc_mem_mode(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn agc_mem_force(&mut self) -> crate::BitWriter<'_, MEM_CONF_SPEC> {
        <crate::BitWriter<'_, MEM_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn pbus_mem_mode(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pbus_mem_force(&mut self) -> crate::BitWriter<'_, MEM_CONF_SPEC> {
        <crate::BitWriter<'_, MEM_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn bc_mem_mode(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn bc_mem_force(&mut self) -> crate::BitWriter<'_, MEM_CONF_SPEC> {
        <crate::BitWriter<'_, MEM_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn i2c_mst_mem_mode(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn i2c_mst_mem_force(&mut self) -> crate::BitWriter<'_, MEM_CONF_SPEC> {
        <crate::BitWriter<'_, MEM_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bits 20:22"]
    #[inline(always)]
    pub fn chan_freq_mem_mode(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 20)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn chan_freq_mem_force(&mut self) -> crate::BitWriter<'_, MEM_CONF_SPEC> {
        <crate::BitWriter<'_, MEM_CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bits 24:26"]
    #[inline(always)]
    pub fn cfr_mem_mode(&mut self) -> crate::FieldWriter<'_, MEM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_CONF_SPEC, 3>>::new(self, 24)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn cfr_mem_force(&mut self) -> crate::BitWriter<'_, MEM_CONF_SPEC> {
        <crate::BitWriter<'_, MEM_CONF_SPEC>>::new(self, 27)
    }
}
#[doc = "`MEM_CONF` register"]
pub struct MEM_CONF_SPEC;
unsafe impl crate::RegisterSpec for MEM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0888_8888;
}
