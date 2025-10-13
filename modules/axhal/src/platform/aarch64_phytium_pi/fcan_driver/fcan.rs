#![allow(unused_imports)]
use tock_registers::{
    interfaces::{Readable, Writeable},
    register_bitfields, register_structs,
    registers::{ReadOnly, ReadWrite, WriteOnly},
    
};
use aarch64_cpu::registers::ReadWriteable;
use core::ptr::NonNull;
use aarch64_cpu::registers::CNTFRQ_EL0;

register_structs! {
    FCanRegs {
        /// Global control register.
        (0x00 => ctrl: ReadWrite<u32, CTRL::Register>),
        (0x04 => intr: ReadWrite<u32>),
        /// Arbitration rate control register.
        (0x08 => arb_rate_ctrl: ReadWrite<u32, ARB_RATE_CTRL::Register>),
        /// Data rate control register.
        (0x0c => dat_rate_ctrl: ReadWrite<u32, DAT_RATE_CTRL::Register>),
        /// Acceptance identifier0 register.
        (0x10 => acc_id0: ReadWrite<u32>),
        (0x14 => acc_id1: ReadWrite<u32>),
        (0x18 => acc_id2: ReadWrite<u32>),
        (0x1c => acc_id3: ReadWrite<u32>),
        /// Acceptance identifier0 mask register.
        (0x20 => acc_id0_mask: ReadWrite<u32>),
        (0x24 => acc_id1_mask: ReadWrite<u32>),
        (0x28 => acc_id2_mask: ReadWrite<u32>),
        (0x2c => acc_id3_mask: ReadWrite<u32>),
        /// Transfer status register.
        (0x30 => xfer_sts: ReadOnly<u32>),
        /// Error counter register.
        (0x34 => err_cnt: ReadOnly<u32>),
        /// FIFO counter register.
        (0x38 => fifo_cnt: ReadOnly<u32, FIFO_CNT::Register>),
        /// DMA request control register.
        (0x3c => dma_ctrl: ReadWrite<u32>),
        /// Transfer enable register.
        (0x40 => xfer_en: ReadWrite<u32>),
        (0x44 => _reserved1: u32),
        /// Frame valid number register.
        (0x48 => frm_info: ReadOnly<u32>),
        (0x4c => _reserved2: [u8; 180]),
        /// TX FIFO shadow register.
        (0x100 => tx_fifo: ReadWrite<u32>),
        (0x104 => _reserved3: [u8; 252]),
        /// RX FIFO shadow register.
        (0x200 => rx_fifo: ReadOnly<u32>),
        (0x204 => _reserved4: [u8; 252]),
        /// Current frame status register.
        (0x300 => rx_info_fifo: ReadOnly<u32>),
        (0x304 => @END),
    }
}


register_bitfields![u32,
    /// Global control register
    CTRL [
        /// Transfer enable
        XFER OFFSET(0) NUMBITS(1) [],
        /// Transmit request
        TXREQ OFFSET(1) NUMBITS(1) [],
        /// Acceptance identifier mask enable
        AIME OFFSET(2) NUMBITS(1) [],
        /// Soft reset (auto clear)
        RST OFFSET(7) NUMBITS(1) [],
        /// Generate frame recv completion interrupt when filtering frames
        RFEIDF OFFSET(8) NUMBITS(1) [],
        /// Generate frame recv completion interrupt when sending frame
        IRFEDT OFFSET(9) NUMBITS(1) [],
        /// Send overload frame
        IOF OFFSET(10) NUMBITS(1) [],
        /// Stuff count, CRC mode
        FDCRC OFFSET(11) NUMBITS(1) [],
    ],

    /// Arbitration rate control register
    ARB_RATE_CTRL [
        /// Bit rate prescaler
        BRP OFFSET(0) NUMBITS(9) [],
        /// Synchronization jump width
        SJW OFFSET(16) NUMBITS(3) [],
        /// Time segment 1
        TSEG1 OFFSET(20) NUMBITS(4) [],
        /// Time segment 2
        TSEG2 OFFSET(24) NUMBITS(3) [],
    ],

    /// Data rate control register
    DAT_RATE_CTRL [
        /// Data bit rate prescaler
        DBRP OFFSET(0) NUMBITS(9) [],
        /// Data synchronization jump width
        DSJW OFFSET(16) NUMBITS(3) [],
        /// Data time segment 1
        DTSEG1 OFFSET(20) NUMBITS(4) [],
        /// Data time segment 2
        DTSEG2 OFFSET(24) NUMBITS(3) [],
    ],

    /// FIFO counter register
    FIFO_CNT [
        /// Receive FIFO valid data number
        RFN OFFSET(0) NUMBITS(7) [],
        /// Transmit FIFO valid data number
        TFN OFFSET(16) NUMBITS(7) [],
    ],
];


/// CAN时序参数常量定义，对应C结构体 FCanBittimingConst
pub struct FCanBitimingConst {
    pub tseg1_min: u32,   // Time segment 1 = prop_seg + phase_seg1
    pub tseg1_max: u32,
    pub tseg2_min: u32,   // Time segment 2 = phase_seg2
    pub tseg2_max: u32,
    pub sjw_max: u32,     // Synchronisation jump width
    pub brp_min: u32,     // Bit-rate prescaler
    pub brp_max: u32,
    pub brp_inc: u32,
}


/// 仲裁段速率默认值
pub const FCAN_ARB_BIT_CONST: FCanBitimingConst = FCanBitimingConst {
    tseg1_min: 1,
    tseg1_max: 16,
    tseg2_min: 1,
    tseg2_max: 8,
    sjw_max: 4,
    brp_min: 1,
    brp_max: 8192,
    brp_inc: 1,
};

/// 数据段速率默认值
pub const FCAN_DATA_BIT_CONST: FCanBitimingConst = FCanBitimingConst {
    tseg1_min: 1,
    tseg1_max: 16,
    tseg2_min: 1,
    tseg2_max: 8,
    sjw_max: 4,
    brp_min: 1,
    brp_max: 8192,
    brp_inc: 1,
};


pub struct FCanFrame {
    pub canid: u32,
    pub candlc: u8,
    pub flags: u8,
    pub data: [u8; 64],
}

impl FCanFrame {
    pub fn new() -> Self {
        Self {
            canid: 0,
            candlc: 0,
            flags: 0,
            data: [0; 64],
        }
    }
}

/// FCAN segment type
#[derive(PartialEq, Clone, Copy)]
pub enum FCanSegmentType {
    Arbitration = 0,
    Data = 1,
}

#[derive(Clone, Copy)]
pub struct FCanBaudrateConfig {
    pub segment: FCanSegmentType,
    pub auto_calc: bool,
    pub baudrate: u32,
    pub sample_point: u32,
    pub prop_seg: u32,
    pub phase_seg1: u32,
    pub phase_seg2: u32,
    pub sjw: u32,
    pub brp: u32,
}

impl FCanBaudrateConfig {
    pub fn new(segment: FCanSegmentType, baudrate: u32) -> Self {
        Self {
            segment,
            auto_calc: true,
            baudrate,
            sample_point: 0,
            prop_seg: 0,
            phase_seg1: 0,
            phase_seg2: 0,
            sjw: 0,
            brp: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub enum FCanFrameType {
    Standard = 0,
    Extended = 1,
}

#[derive(Clone, Copy)]
pub struct FCanIdMaskConfig {
    pub filter_index: u32,
    pub id: u32,
    pub mask: u32,
    pub frame_type: FCanFrameType,
}

pub struct FCanCtrl {
    base: NonNull<FCanRegisters>,
    instance_id: u32,
    is_ready: bool,
    use_canfd: bool,
    caps: u32,
}

#[repr(C)]
pub struct FCanRegisters(FCanRegs);

unsafe impl Send for FCanCtrl {}
unsafe impl Sync for FCanCtrl {}

impl FCanCtrl {
    pub const fn new(base: *mut u8, instance_id: u32) -> Self {
        Self {
            base: NonNull::new(base).unwrap().cast(),
            instance_id,
            is_ready: false,
            use_canfd: false,
            caps: 0,
        }
    }

    const fn regs(&self) -> &FCanRegs {
        unsafe { &self.base.as_ref().0 }
    }

    pub fn dump_reg(&self) {
        info!("FCAN Registers Dump:");
        info!("CTRL:         {:032b}", self.regs().ctrl.get());
        info!("INTR:         {:032b}", self.regs().intr.get());
        info!("XFER_STS:    {:032b}", self.regs().xfer_sts.get());
        info!("ERR_CNT:     {:032b}", self.regs().err_cnt.get());
        info!("FIFO_CNT:    {:032b}", self.regs().fifo_cnt.get());
        info!("DMA_CTRL:    {:032b}", self.regs().dma_ctrl.get());
        info!("XFER_EN:     {:032b}", self.regs().xfer_en.get());
        info!("FRM_INFO:    {:032b}", self.regs().frm_info.get());
    }

    pub fn init(&mut self) -> Result<(), &'static str> {
        self.dump_reg();
        info!("before Initializing CAN controller reg stauts");

         // 复位CAN控制器
        let regs = self.regs();

        // 清除控制寄存器，确保CAN控制器停止传输
        regs.ctrl.set(0);
        let reg_value = regs.ctrl.get();
        info!("Initial ctrl value: {:#x}", reg_value);
        
        // 检查是否成功进入配置模式（传输使能位应该为0）
        if (reg_value & 1) != 0 {  // FCAN_CTRL_XFER_MASK = 0x1
            info!("CAN is not in configuration mode.");
            return Err("CAN is not in configuration mode");
        }
        let xfer_status = self.regs().xfer_sts.get();
        info!("init status can status: (0b{:032b}, bit[7]={}, bit[9]={})", 
              xfer_status, 
              (xfer_status >> 7) & 1, 
              (xfer_status >> 9) & 1);


        self.is_ready = true;

        info!("CAN controller initialized successfully");
        Ok(())
    }

    pub fn set_canfd_enable(&mut self, enable: bool) {
        self.use_canfd = enable;
        if enable {
            self.regs().ctrl.modify(CTRL::FDCRC::SET);
            self.regs().ctrl.modify(CTRL::IOF::SET);
            info!("CAN FD mode enabled, ctrl: {:032b}", self.regs().ctrl.get());
        } else {
            self.regs().ctrl.modify(CTRL::FDCRC::CLEAR);
        }
        info!("CAN interrupt status: {:032b}", self.regs().intr.get());
        //self.regs().intr.set(1 << 8);
    }
    
    pub fn set_can_mode(&mut self, mode: bool) {
        if mode {
            self.regs().ctrl.modify(CTRL::TXREQ::SET);
            info!("CAN set send and receive mode");

        }else{
            info!("CAN set receive mode");
            self.regs().ctrl.modify(CTRL::TXREQ::CLEAR);
            
        }
        let ctrl_value = self.regs().ctrl.get();
        info!("CAN mode set, ctrl: {:#x} (0b{:032b})", ctrl_value, ctrl_value);
    }


    pub fn set_enable(&mut self, enable: bool) {
        if enable {
            self.regs().ctrl.modify(CTRL::XFER::SET);
            info!("CAN controller enabled");
        } else {
            self.regs().ctrl.modify(CTRL::XFER::CLEAR);
            info!("CAN controller disabled");
        }
        self.dump_reg();
    }

    pub fn set_baudrate(&mut self, config: &FCanBaudrateConfig) -> Result<(), &'static str> {
        if !self.is_ready {
            return Err("CAN controller not initialized");
        }

        let mut timing_config = *config;
        
        // 如果启用自动计算，先计算波特率参数
        if config.auto_calc {
            self.calc_bittiming(&mut timing_config)?;
        }

        // 设置时序参数，参考C代码FCanSetTiming
        self.set_timing(&timing_config)?;
        
        Ok(())
    }

    /// 设置CAN时序参数，参考C代码FCanSetTiming
    fn set_timing(&mut self, config: &FCanBaudrateConfig) -> Result<(), &'static str> {
        // 暂时禁用传输，如C代码所示
        let transfer_enable = (self.regs().ctrl.get() & 1) != 0;
        if transfer_enable {
            self.regs().ctrl.modify(CTRL::XFER::CLEAR);
        }
        info!("Setting timing, ctrl before: {:#x}", self.regs().ctrl.get());
        

        // 构建寄存器值，按照C代码的位布局
        let reg_val = ((config.brp.saturating_sub(1)) << 16) |
                      ((config.prop_seg.saturating_sub(1)) << 2) |
                      ((config.phase_seg1.saturating_sub(1)) << 5) |
                      ((config.phase_seg2.saturating_sub(1)) << 8) |
                      (config.sjw.saturating_sub(1));
        info!("Setting timing: brp={}, prop_seg={}, phase_seg1={}, phase_seg2={}, sjw={}", 
              config.brp, config.prop_seg, config.phase_seg1, config.phase_seg2, config.sjw);

        if reg_val == 0 {
            return Err("Invalid timing configuration");
        }

        // 根据段类型写入对应寄存器
        match config.segment {
            FCanSegmentType::Arbitration => {
                // 直接写入完整寄存器值，而不是使用字段组合
                self.regs().arb_rate_ctrl.set(reg_val);
                info!("Arbitration timing set, arb_rate_ctrl: {:#x}", self.regs().arb_rate_ctrl.get());
            },
            FCanSegmentType::Data => {
                self.regs().dat_rate_ctrl.set(reg_val);
                info!("Data timing set, dat_rate_ctrl: {:#x}", self.regs().dat_rate_ctrl.get());
            }
        }
/* 
        // 恢复传输使能状态
        if transfer_enable {
            self.regs().ctrl.modify(CTRL::XFER::SET);
        }
*/
        Ok(())
    }

    /// 自动计算波特率参数，完整版本的FCanCalcBittiming
    fn calc_bittiming(&self, config: &mut FCanBaudrateConfig) -> Result<(), &'static str> {
        const FCAN_CLK_FREQ_HZ: u32 = 200000000;
        const CAN_CALC_SYNC_SEG: u32 = 1;
        const CAN_CALC_MAX_ERROR: u32 = 50; // 最大误差5%
        
        let btc = if config.segment == FCanSegmentType::Arbitration {
            &FCAN_ARB_BIT_CONST
        } else {
            &FCAN_DATA_BIT_CONST
        };
        
        let target_baudrate = config.baudrate;
        let sample_point_nominal = if config.sample_point != 0 {
            config.sample_point
        } else {
            // 根据波特率选择采样点
            if target_baudrate > 4_000_000 { 650 }
            else if target_baudrate > 2_000_000 { 680 }
            else if target_baudrate > 1_000_000 { 725 }
            else if target_baudrate > 800_000 { 750 }
            else if target_baudrate > 500_000 { 800 }
            else { 875 }
        };

        let mut best_baudrate_error = u32::MAX;
        let mut best_sample_point_error = u32::MAX;
        let mut best_tseg = 0;
        let mut best_brp = 0;

        // 遍历所有可能的tseg组合，从最大到最小
        for tseg in ((btc.tseg1_min + btc.tseg2_min) * 2..=(btc.tseg1_max + btc.tseg2_max) * 2 + 1).rev() {
            let tsegall = CAN_CALC_SYNC_SEG + tseg / 2;

            // 计算BRP值，包括tseg余数补偿
            let mut brp = FCAN_CLK_FREQ_HZ / (tsegall * target_baudrate) + (tseg % 2);
            
            // 选择系统可能的BRP步长
            brp = (brp / btc.brp_inc) * btc.brp_inc;

            // 检查BRP范围
            if brp < btc.brp_min || brp > btc.brp_max {
                continue;
            }

            // 计算实际波特率和误差
            let baudrate = FCAN_CLK_FREQ_HZ / (brp * tsegall);
            let baudrate_error = if target_baudrate > baudrate {
                target_baudrate - baudrate
            } else {
                baudrate - target_baudrate
            };

            // 如果波特率误差更大，跳过
            if baudrate_error > best_baudrate_error {
                continue;
            }

            // 如果找到更好的波特率，重置采样点误差
            if baudrate_error < best_baudrate_error {
                best_sample_point_error = u32::MAX;
            }

            // 计算采样点参数
            let (_tseg1, _tseg2, sample_point_error) = self.update_sample_point(
                btc, sample_point_nominal, tseg / 2
            );

            // 检查采样点误差
            if sample_point_error > best_sample_point_error {
                continue;
            }

            // 更新最佳参数
            best_sample_point_error = sample_point_error;
            best_baudrate_error = baudrate_error;
            best_tseg = tseg / 2;
            best_brp = brp;

            // 如果找到完美匹配，提前退出
            if baudrate_error == 0 && sample_point_error == 0 {
                break;
            }
        }

        // 检查波特率误差是否在可接受范围内
        if best_baudrate_error != 0 {
            let error_permille = (best_baudrate_error as u64 * 1000) / target_baudrate as u64;
            if error_permille > CAN_CALC_MAX_ERROR as u64 {
                return Err("Baudrate error too large");
            }
        }

        // 计算最终的时序参数
        let (tseg1, tseg2, _) = self.update_sample_point(
            btc, sample_point_nominal, best_tseg
        );

        config.prop_seg = tseg1 / 2;
        config.phase_seg1 = tseg1 - config.prop_seg;
        config.phase_seg2 = tseg2;
        config.brp = best_brp;

        // 设置SJW参数
        config.sjw = if config.sjw == 0 || btc.sjw_max == 0 {
            1
        } else {
            let mut sjw = config.sjw;
            if sjw > btc.sjw_max {
                sjw = btc.sjw_max;
            }
            if tseg2 < sjw {
                sjw = tseg2;
            }
            sjw
        };

        // 验证最终波特率计算
        let final_baudrate = FCAN_CLK_FREQ_HZ / (config.brp * (CAN_CALC_SYNC_SEG + tseg1 + tseg2));
        if final_baudrate != target_baudrate {
            info!("Calculated baudrate {} differs from target {}", final_baudrate, target_baudrate);
        }

        info!("Calculated timing: brp={}, prop_seg={}, phase_seg1={}, phase_seg2={}, sjw={}", 
              config.brp, config.prop_seg, config.phase_seg1, config.phase_seg2, config.sjw);

        Ok(())
    }

    /// 更新采样点参数，对应C代码中的FCanUpdateSamplePoint
    fn update_sample_point(&self, btc: &FCanBitimingConst, sample_point_nominal: u32, tseg: u32) 
        -> (u32, u32, u32) {
        let mut best_tseg1 = 0;
        let mut best_tseg2 = 0;
        let mut best_error = u32::MAX;

        // 遍历所有可能的tseg1和tseg2组合
        for tseg1 in btc.tseg1_min..=btc.tseg1_max.min(tseg) {
            let tseg2 = tseg - tseg1;
            
            if tseg2 < btc.tseg2_min || tseg2 > btc.tseg2_max {
                continue;
            }

            // 计算当前采样点 (以千分之一为单位)
            let current_sample_point = ((1 + tseg1) * 1000) / (1 + tseg1 + tseg2);
            
            // 计算采样点误差
            let error = if current_sample_point > sample_point_nominal {
                current_sample_point - sample_point_nominal
            } else {
                sample_point_nominal - current_sample_point
            };

            if error < best_error {
                best_error = error;
                best_tseg1 = tseg1;
                best_tseg2 = tseg2;
            }
        }

        (best_tseg1, best_tseg2, best_error)
    }


        /// 将DLC值转换为实际数据长度，模拟FCanGetDlcLen函数
    fn get_dlc_len(&self, dlc: u32) -> u8 {
        const DLC_TABLE: [u8; 16] = [
            0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 20, 24, 32, 48, 64
        ];
        if dlc < 16 {
            DLC_TABLE[dlc as usize]
        } else {
            0
        }
    }

    /// 将数据长度转换为DLC值，模拟FCanSetDlcLen函数
    fn set_dlc_len(&self, dlc_len: u8) -> u8 {
        const DLC_TABLE: [u8; 16] = [
            0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 20, 24, 32, 48, 64
        ];
        for i in 0..16 {
            if DLC_TABLE[i] == dlc_len {
                return i as u8;
            }
        }
        0
    }

    /// 将CAN帧转换为发送缓冲区格式，模拟C代码中的FCanFrameToBuf

    fn frame_to_buf(&self, frame: &FCanFrame, buf: &mut [u32]) -> usize {
        let mut len = 0;
        
        // 获取发送数据长度
        let can_send_dlc = self.set_dlc_len(frame.candlc);
        info!("CAN send DLC: {}, original candlc: {}", can_send_dlc, frame.candlc);
        
        // 检查是否为扩展帧
        if (frame.canid & CAN_EFF_FLAG) != 0 {
            info!("Processing extended frame with canid: 0x{:X}", frame.canid);
            
            // 扩展帧处理
            let extended_id = frame.canid & CAN_EFF_MASK;
            let mut id = ((extended_id << 1)  & 0x7FFFE) |  // ID2: 最低1位 -> 第18位  
                        (((extended_id >> 18) << 21 ) &0xFFE00000)|  // ID1: 高11位 -> 第31-21位
                        FCAN_IDR_IDE_MASK | 
                        FCAN_IDR_SRR_MASK;

            
            if (frame.canid & CAN_RTR_FLAG) != 0 {
                id |= FCAN_IDR_RTR_MASK;
            }
            
            buf[len] = id.swap_bytes(); // be32_to_cpu
            info!("Extended frame ID word: 0x{:08X} (after swap: 0x{:08X})", id, buf[len]);
            len += 1;
            
            // DLC处理
            let mut dlc = if self.use_canfd {
                info!("Using CAN-FD protocol for extended frame");
                let mut dlc_val = (can_send_dlc as u32) << FCANFD_IDR_EDLC_SHIFT;
                dlc_val |= FTCANFD_ID2_FDL_MASK;
                
                let mut frame_flags = frame.flags;
                frame_flags |= CANFD_BRS;
                
                if (frame_flags & CANFD_BRS) != 0 {
                    dlc_val |= FTCANFD_ID2_BRS_MASK;
                }
                if (frame_flags & CANFD_ESI) != 0 {
                    dlc_val |= FTCANFD_ID2_ESI_MASK;
                }
                dlc_val
            } else {
                info!("Using CAN2.0 protocol for extended frame");
                (can_send_dlc as u32) << FCAN_IDR_EDLC_SHIFT
            };
        
            
        } else {
            info!("Processing standard frame with canid: 0x{:X}", frame.canid);
            
            // 标准帧处理
            let mut id = ((frame.canid & CAN_SFF_MASK) << FCAN_IDR_ID1_SHIFT); // 第31-21位
            if (frame.canid & CAN_RTR_FLAG) != 0 {
                id |= FCAN_IDR_SRR_MASK;
            }
            
            // DLC处理
            let dlc = if self.use_canfd {
                info!("Using CAN-FD protocol for standard frame");
                let mut dlc_val = ((can_send_dlc as u32) << FCANFD_IDR1_SDLC_SHIFT) | FTCANFD_IDR_PAD_MASK;
                dlc_val |= FTCANFD_ID1_FDL_MASK;
                
                let mut frame_flags = frame.flags;
                frame_flags |= CANFD_BRS;
                
                if (frame_flags & CANFD_BRS) != 0 {
                    dlc_val |= FTCANFD_ID1_BRS_MASK;
                }
                if (frame_flags & CANFD_ESI) != 0 {
                    dlc_val |= FTCANFD_ID1_ESI_MASK;
                }
                dlc_val
            } else {
                info!("Using CAN2.0 protocol for standard frame");
                ((can_send_dlc as u32) << FCAN_IDR_SDLC_SHIFT) | FCAN_IDR_PAD_MASK
            };
            
            // 标准帧：ID和DLC合并在一个字中
            id |= dlc;
            buf[len] = id.swap_bytes(); // be32_to_cpu
            info!("Standard frame ID+DLC word: 0x{:08X} (after swap: 0x{:08X})", id, buf[len]);
            len += 1;
        }
        
        // 数据帧处理
        if (frame.canid & CAN_RTR_FLAG) == 0 {
            info!("Processing data frame with {} bytes", frame.candlc);
            let mut j = 0;
            let mut i = frame.candlc as i32;
            info!("Data length to process: {}", i);
            
            while i > 0 {
                // 按32位读取数据，小端序组织
                info!("fill data");
                let mut data_word: u32 = 0;
                for byte_offset in 0..4 {
                    if j + byte_offset < frame.data.len() && byte_offset < i as usize {
                        data_word |= (frame.data[j + byte_offset] as u32) << (byte_offset * 8);
                    }
                }
                buf[len] = data_word; // 数据部分不需要字节序转换
                len += 1;
                j += 4;
                i -= 4;
            }
        } else {
            info!("RTR frame - no data to process");
        }
        
        // 打印完整的buf内容
        info!("Complete buffer contents (len={}): {:?}", len, &buf[0..len]);
        for (i, word) in buf[0..len].iter().enumerate() {
            info!("buf[{}] = 0x{:08X}", i, word);
        }
        
        len
    }
    pub fn send_frame(&mut self, frame: &FCanFrame) -> Result<(), &'static str> {
        if !self.is_ready {
            return Err("CAN controller not initialized");
        }
        self.dump_reg();
        info!("before send frame can status: (0b{:032b}, bit[7]={}, bit[9]={})", 
              self.regs().xfer_sts.get(), 
              (self.regs().xfer_sts.get() >> 7) & 1, 
              (self.regs().xfer_sts.get() >> 9) & 1);

        // 使用正确的FIFO满检查逻辑
        if self.is_tx_fifo_full() {
            info!("TX FIFO is full, cannot send frame");
            return Ok(());
        }


        let ctrl_value = self.regs().ctrl.get();
        info!("CAN mode set, ctrl: {:#x} (0b{:032b})", ctrl_value, ctrl_value);
        
        // 按照C代码的实现，使用FCanFrameToBuf将帧转换为缓冲区，然后逐个写入TX FIFO
        let mut buf = [0u32; (FCAN_DATA_LENGTH / 4) + 2];
        let len = self.frame_to_buf(frame, &mut buf);
        info!("Prepared CAN frame for sending, buffer length: {}", len);
        buf[0] = 0x76021800; //canid  0x23
        buf[1] = 0x00000020;  //dlc  8
        buf[2] = 0x03020100; //data  0 1 2 3
        buf[3] = 0x07060504;// data  4 5 6 7

        // 打印FIFO的内容
        info!("发送FIFO内容:");
        
        for i in 0..4 {
            // 像C代码一样，所有数据都写入同一个TX FIFO寄存器
            // 硬件会自动管理FIFO指针递增
            self.regs().tx_fifo.set(buf[i]);
            info!("写入TX FIFO[{}]: {:#x}", i, buf[i]);
            let fifo_cnt = self.regs().fifo_cnt.get();
            info!("CAN TX FIFO count: {:#x}", fifo_cnt);
        }
        self.dump_reg();
        info!("after send frame can status: (0b{:032b}, bit[7]={}, bit[9]={})", 
              self.regs().xfer_sts.get(), 
              (self.regs().xfer_sts.get() >> 7) & 1, 
              (self.regs().xfer_sts.get() >> 9) & 1);
        Ok(())
    }

    pub fn recv_frame(&mut self, frame: &mut FCanFrame) -> Result<(), &'static str> {
        if !self.is_ready {
            return Err("CAN controller not initialized");
        }

        // 使用正确的FIFO状态检查逻辑
        if self.is_rx_fifo_empty() {
            return Err("RX FIFO empty");
        }


        // 清空帧数据 - 对应C代码中的memset(frame_p, 0, sizeof(FCanFrame))
        *frame = FCanFrame::new();

        // 读取第一个字（帧ID和控制信息） - 对应FCAN_READ_REG32(base_address, FCAN_RX_FIFO_OFFSET)
        let canid = self.regs().rx_fifo.get();
        // if canid is big-endian, use swap change to little-endian
        let canid = canid.swap_bytes(); // be32_to_cpu

        let dlc: u32;
        
        // 检查是否为CANFD帧
        if canid & FTCANFD_ID1_FDL_MASK != 0 {
            info!("enter canid & FTCANFD_ID1_FDL_MASK");
            
            if canid & FTCANFD_ID1_BRS_MASK != 0 {
                frame.flags |= CANFD_BRS;
            }
            
            if canid & FTCANFD_ID1_ESI_MASK != 0 {
                frame.flags |= CANFD_ESI;
            }
            
            // dlc = FTCANFD_ID1_SDLC_GET(canid); - 对应GET_REG32_BITS((canid),14, 11)
            dlc = (canid >> 11) & 0xF;
        } else {
            // dlc = FCAN_IDR_DLC_GET(canid); - 对应GET_REG32_BITS((canid), 17, 14)
            dlc = (canid >> 14) & 0xF;
        }

        // The received frame is a standard format frame
        // frame_p->canid = FCAN_IDR_ID1_GET(canid); - 对应GET_REG32_BITS((canid), 31, 21)
        frame.canid = (canid >> FCAN_IDR_ID1_SHIFT) & CAN_SFF_MASK;
        
        if canid & FCAN_IDR_SRR_MASK != 0 {
            info!("enter if (canid & FCAN_IDR_SRR_MASK)");
            frame.canid |= CAN_RTR_FLAG;
        }

        // frame_p->candlc = FCanGetDlcLen(dlc);
        frame.candlc = self.get_dlc_len(dlc);

        // 如果不是RTR帧，读取数据
        if (frame.canid & CAN_RTR_FLAG) == 0 {
            let mut j = 0;
            let mut i = frame.candlc as i32;
            
            // 对应C代码: for (i = frame_p->candlc; i > 0; i -= 4)
            while i > 0 {
                // *(u32 *)(frame_p->data + j) = FCAN_READ_REG32(base_address, FCAN_RX_FIFO_OFFSET);
                let data_word = self.regs().rx_fifo.get();
                
                // 将32位数据按字节存储到帧数据中
                for byte_idx in 0..4 {
                    if j + byte_idx < frame.data.len() && byte_idx < i as usize {
                        frame.data[j + byte_idx] = ((data_word >> (byte_idx * 8)) & 0xFF) as u8;
                    }
                }
                
                j += 4;
                i -= 4;
            }
            
            // 对应C代码: if (i > 0) { *(u32 *)(frame_p->data + j) = FCAN_READ_REG32(...); }
            // 注意：在while循环结束时，如果i > 0说明还有剩余数据需要读取
            // 但在我们的实现中，这种情况已经在while循环中处理了
        }
        self.dump_reg();
        
        Ok(()) // 对应return FCAN_SUCCESS;
    }



    /// 设置ID掩码过滤器，支持标准/扩展帧
    pub fn set_id_mask_filter(&mut self, config: &FCanIdMaskConfig) -> Result<(), &'static str> {
        if config.filter_index > 3 {
            return Err("Invalid filter index");
        }

        // 标准帧需要左移18位 - 使用FCAN_ACC_IDN_SHIFT
        let (id, mask) = match config.frame_type {
            FCanFrameType::Standard => (config.id << 18, config.mask << 18), // FCAN_ACC_IDN_SHIFT
            _ => (config.id, config.mask),
        };


        match config.filter_index {
            0 => {
                self.regs().acc_id0.set(id);
                self.regs().acc_id0_mask.set(mask);
            },
            1 => {
                self.regs().acc_id1.set(id);
                self.regs().acc_id1_mask.set(mask);
            },
            2 => {
                self.regs().acc_id2.set(id);
                self.regs().acc_id2_mask.set(mask);
            },
            3 => {
                self.regs().acc_id3.set(id);
                self.regs().acc_id3_mask.set(mask);
            },
            _ => return Err("Invalid filter index"),
        }

        Ok(())
    }

    pub fn enable_id_mask_filter(&mut self) {
        self.regs().ctrl.modify(CTRL::AIME::SET);
    }


    pub fn disable_id_mask_filter(&mut self) {
        self.regs().ctrl.modify(CTRL::AIME::CLEAR);
    }

    pub fn is_rx_fifo_empty(&self) -> bool {
        let fifo_cnt = self.regs().fifo_cnt.get();
        // 对应C代码: FCAN_RX_FIFO_EMPTY(base_addr) (0 == FCAN_FIFO_CNT_RFN_GET(...))
        fcan_fifo_cnt_rfn_get(fifo_cnt) == 0
    }

    pub fn is_tx_fifo_full(&self) -> bool {
        let fifo_cnt = self.regs().fifo_cnt.get();
        let tfn = fcan_fifo_cnt_tfn_get(fifo_cnt);
        
        // 对应C代码宏的逻辑
        if self.use_canfd {
            // FCANFD_TX_FIFO_FULL: ((CAN_FIFO_BYTE_LEN) - (4 * tfn)) < KEEP_CANFD_FIFO_MIN_LEN
            (CAN_FIFO_BYTE_LEN - (4 * tfn)) < KEEP_CANFD_FIFO_MIN_LEN
        } else {
            // FCAN_TX_FIFO_FULL: ((CAN_FIFO_BYTE_LEN) - (4 * tfn)) < KEEP_CAN_FIFO_MIN_LEN
            (CAN_FIFO_BYTE_LEN - (4 * tfn)) < KEEP_CAN_FIFO_MIN_LEN
        }
    }

    pub fn get_error_counters(&self) -> u32 {
        self.regs().err_cnt.get()
    }

    pub fn deinit(&mut self) {
        self.regs().ctrl.write(CTRL::XFER::CLEAR);
        self.is_ready = false;
    }
    
}

pub const CAN_EFF_FLAG: u32 = 0x80000000;
pub const CAN_RTR_FLAG: u32 = 0x40000000;
pub const CAN_SFF_MASK: u32 = 0x000007FF;
pub const CAN_EFF_MASK: u32 = 0x1FFFFFFF;

pub const CANFD_BRS: u8 = 0x03;
pub const CANFD_ESI: u8 = 0x04;

pub const FCAN_DATA_LENGTH: usize = 64;

pub const STANDARD_FRAME: u32 = 0;
pub const EXTEND_FRAME: u32 = 1;

// FCAN控制寄存器位掩码
pub const FCAN_CTRL_XFER_MASK: u32 = 1 << 0;   // Transfer enable
pub const FCAN_CTRL_TXREQ_MASK: u32 = 1 << 1;  // Transmit request
pub const FCAN_CTRL_AIME_MASK: u32 = 1 << 2;   // Acceptance identifier mask enable
pub const FCAN_CTRL_RST_MASK: u32 = 1 << 7;    // Soft reset
pub const FCAN_CTRL_RFEIDF_MASK: u32 = 1 << 8; // Frame recv completion interrupt when filtering
pub const FCAN_CTRL_IRFEDT_MASK: u32 = 1 << 9; // Frame recv completion interrupt when sending
pub const FCAN_CTRL_IOF_MASK: u32 = 1 << 10;   // Send overload frame
pub const FCAN_CTRL_FDCRC_MASK: u32 = 1 << 11; // Stuff count, CRC mode

// CANFD位掩码
pub const FTCANFD_ID1_FDL_MASK: u32 = 1 << 18;  // CANFD Standard FDF
pub const FTCANFD_ID1_BRS_MASK: u32 = 1 << 16;  // CANFD Standard BRS
pub const FTCANFD_ID1_ESI_MASK: u32 = 1 << 15;  // CANFD Standard ESI
pub const FTCANFD_IDR_PAD_MASK: u32 = 0x000007FF; // CANFD Standard msg padding

pub const FTCANFD_ID2_FDL_MASK: u32 = 1 << 31;  // CANFD Extended FDF
pub const FTCANFD_ID2_BRS_MASK: u32 = 1 << 29;  // CANFD Extended BRS
pub const FTCANFD_ID2_ESI_MASK: u32 = 1 << 28;  // CANFD Extended ESI
pub const FTCANFD_ID2_EDLC_MASK: u32 = 0x0000000F; // CANFD Extended DLC mask

// CAN帧ID相关位掩码和移位
pub const FCAN_IDR_ID1_SHIFT: u32 = 21;         // Standard Message Identifier shift
pub const FCAN_IDR_SDLC_SHIFT: u32 = 14;        // Standard DLC shift
pub const FCAN_IDR_EDLC_SHIFT: u32 = 26;        // Standard Extended DLC shift
pub const FCANFD_IDR_EDLC_SHIFT: u32 = 24;    // CANFD Extended DLC shift
pub const FCANFD_IDR1_SDLC_SHIFT: u32 = 11;     // CANFD Standard DLC shift
pub const FCAN_IDR_SRR_MASK: u32 = 1 << 20;     // Substitute remote TXreq
pub const FCAN_IDR_IDE_MASK: u32 = 1 << 19;     // Identifier extension
pub const FCAN_IDR_RTR_MASK: u32 = 1 << 0;      // Remote TX request
pub const FCAN_IDR_PAD_MASK: u32 = 0x00003FFF;  // Standard msg padding

// FCAN成功/失败代码
pub const FCAN_SUCCESS: i32 = 0;
pub const FCAN_FAILURE: i32 = -1;
pub const FCAN_INVAL_PARAM: i32 = -2;

// FCAN ID定义
pub const FCAN0_ID: u32 = 0;
pub const FCAN1_ID: u32 = 1;
pub const FCAN_NUM: u32 = 2;

// FIFO相关常量定义
pub const CAN_FIFO_BYTE_LEN: u32 = 256;         // CAN FIFO总字节长度
pub const KEEP_CAN_FIFO_MIN_LEN: u32 = 64;      // CAN FIFO保持的最小长度
pub const KEEP_CANFD_FIFO_MIN_LEN: u32 = 68;    // CANFD FIFO保持的最小长度

// FIFO计数器位掩码宏
pub const FCAN_FIFO_CNT_RFN_MASK: u32 = 0x7F;   // Receive FIFO valid data number mask
pub const FCAN_FIFO_CNT_TFN_MASK: u32 = 0x7F;   // Transmit FIFO valid data number mask

// 提取FIFO计数的宏函数等效实现
pub const fn fcan_fifo_cnt_rfn_get(x: u32) -> u32 {
    x & 0x7F // GET_REG32_BITS((x), 6, 0)
}

pub const fn fcan_fifo_cnt_tfn_get(x: u32) -> u32 {
    (x >> 16) & 0x7F // GET_REG32_BITS((x), 22, 16)
}
