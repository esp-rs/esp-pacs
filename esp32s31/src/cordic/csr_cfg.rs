#[doc = "Register `CSR_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CSR_CFG` writer"]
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
    #[doc = "Bits 0:3 - Used to inicate the type of operation currently being performed"]
    #[inline(always)]
    pub fn func(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Instruct the cordic calculate cycle number"]
    #[inline(always)]
    pub fn pres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - The scaling of Input argument"]
    #[inline(always)]
    pub fn scale(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 17:18 - Select Cordic Module data transfer Mode,2'd0: reg_in,reg_out, no zero mode, 2'd1: dma_in, reg_out, no zero mode, 2'd2: dma_loop, 2'd3: reg_in, reg_out, zero mode"]
    #[inline(always)]
    pub fn work_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - Result number"]
    #[inline(always)]
    pub fn res_num(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Argument number"]
    #[inline(always)]
    pub fn arg_num(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Result Size, 0: q1.15, 1: q1.31"]
    #[inline(always)]
    pub fn res_size(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Argument Size, 0: q1.15, 1: q1.31"]
    #[inline(always)]
    pub fn arg_size(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 29 - Used to synchronize register data to the computing core and start calculate"]
    #[inline(always)]
    pub fn update_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Used to indicate whether the operation all result has been stored in the result register"]
    #[inline(always)]
    pub fn res_all_rdy_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Used to indicate whether the operation result has been stored in the result register"]
    #[inline(always)]
    pub fn res_rdy_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Used to inicate the type of operation currently being performed"]
    #[inline(always)]
    pub fn func(&mut self) -> crate::FieldWriter<'_, CSR_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, CSR_CFG_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Instruct the cordic calculate cycle number"]
    #[inline(always)]
    pub fn pres(&mut self) -> crate::FieldWriter<'_, CSR_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, CSR_CFG_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - The scaling of Input argument"]
    #[inline(always)]
    pub fn scale(&mut self) -> crate::FieldWriter<'_, CSR_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, CSR_CFG_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 17:18 - Select Cordic Module data transfer Mode,2'd0: reg_in,reg_out, no zero mode, 2'd1: dma_in, reg_out, no zero mode, 2'd2: dma_loop, 2'd3: reg_in, reg_out, zero mode"]
    #[inline(always)]
    pub fn work_mode(&mut self) -> crate::FieldWriter<'_, CSR_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, CSR_CFG_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bit 19 - Result number"]
    #[inline(always)]
    pub fn res_num(&mut self) -> crate::BitWriter<'_, CSR_CFG_SPEC> {
        <crate::BitWriter<'_, CSR_CFG_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Argument number"]
    #[inline(always)]
    pub fn arg_num(&mut self) -> crate::BitWriter<'_, CSR_CFG_SPEC> {
        <crate::BitWriter<'_, CSR_CFG_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Result Size, 0: q1.15, 1: q1.31"]
    #[inline(always)]
    pub fn res_size(&mut self) -> crate::BitWriter<'_, CSR_CFG_SPEC> {
        <crate::BitWriter<'_, CSR_CFG_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Argument Size, 0: q1.15, 1: q1.31"]
    #[inline(always)]
    pub fn arg_size(&mut self) -> crate::BitWriter<'_, CSR_CFG_SPEC> {
        <crate::BitWriter<'_, CSR_CFG_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 29 - Used to synchronize register data to the computing core and start calculate"]
    #[inline(always)]
    pub fn update_flag(&mut self) -> crate::BitWriter<'_, CSR_CFG_SPEC> {
        <crate::BitWriter<'_, CSR_CFG_SPEC>>::new(self, 29)
    }
}
#[doc = "`CSR_CFG` register"]
pub struct CSR_CFG_SPEC;
unsafe impl crate::RegisterSpec for CSR_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
