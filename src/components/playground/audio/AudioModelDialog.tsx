import { useTranslation } from 'react-i18next'
import { parseList } from '../shared/format'
import { ModelFormDialog } from '../shared/model-form-dialog'
import type {
  AudioModel,
  AudioModelDraft,
  AudioProtocol,
} from '@/store/audio-playground-store'
import {
  audioProtocolDefaults,
  audioProtocolOptions,
  buildImportedAudioModels,
} from './audio-protocol'

interface AudioModelDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  /** Present when editing; absent when adding */
  model?: AudioModel
  onSave: (draft: AudioModelDraft) => unknown
  onSaveMany: (drafts: AudioModelDraft[]) => unknown
}

export function AudioModelDialog({
  open,
  onOpenChange,
  model,
  onSave,
  onSaveMany,
}: AudioModelDialogProps) {
  const { t } = useTranslation()
  const defaults = audioProtocolDefaults(model?.protocol)

  return (
    <ModelFormDialog<AudioModelDraft>
      open={open}
      onOpenChange={onOpenChange}
      editing={model !== undefined}
      formKey={model?.id ?? 'new'}
      title={
        model
          ? t('playground.audio.modelDialog.editTitle')
          : t('playground.audio.modelDialog.addTitle')
      }
      description={t('playground.audio.modelDialog.description')}
      protocolLabel={t('playground.audio.modelDialog.protocol')}
      protocolOptions={audioProtocolOptions(t)}
      defaultProtocol="seed-audio"
      protocolHint={t('playground.audio.modelDialog.protocolHint')}
      optionFields={[
        {
          key: 'outputFormats',
          label: t('playground.audio.modelDialog.outputFormats'),
          placeholder: defaults.outputFormats.join(', '),
          initial: (model?.outputFormats?.length
            ? model.outputFormats
            : defaults.outputFormats
          ).join(', '),
        },
        {
          key: 'sampleRates',
          label: t('playground.audio.modelDialog.sampleRates'),
          placeholder: defaults.sampleRates.join(', '),
          initial: (model?.sampleRates?.length
            ? model.sampleRates
            : defaults.sampleRates
          ).join(', '),
        },
        {
          key: 'targetLanguages',
          label: t('playground.audio.modelDialog.targetLanguages'),
          placeholder: defaults.targetLanguages.join(', '),
          initial: (model?.targetLanguages?.length
            ? model.targetLanguages
            : defaults.targetLanguages
          ).join(', '),
        },
      ]}
      optionsHint={t('playground.audio.modelDialog.optionsHint')}
      showSupportsImageInput={false}
      initial={
        model
          ? {
              name: model.name,
              modelId: model.modelId,
              protocol: model.protocol,
              sourceKind: model.source.kind,
              channelId:
                model.source.kind === 'channel' ? model.source.channelId : '',
              tokenId:
                model.source.kind === 'channel' ? model.source.tokenId : null,
              baseUrl:
                model.source.kind === 'custom' ? model.source.baseUrl : '',
              apiKey: model.source.kind === 'custom' ? model.source.apiKey : '',
            }
          : undefined
      }
      importCopy={{
        title: t('playground.audio.modelDialog.importTitle'),
        hint: t('playground.audio.modelDialog.importHint'),
        action: t('playground.audio.modelDialog.importAction'),
        dialogTitle: t('playground.audio.import.title'),
        dialogDescription: t('playground.audio.import.description'),
      }}
      importProtocolLabel={t('playground.audio.import.protocol')}
      importProtocolHint={t('playground.audio.import.protocolHint')}
      importProtocolOptions={audioProtocolOptions(t)}
      defaultImportProtocol="seed-audio"
      buildImportedDrafts={selection =>
        buildImportedAudioModels({
          ...selection,
          protocols: selection.protocols as ReadonlyMap<string, AudioProtocol>,
        })
      }
      onSubmit={values =>
        onSave({
          name: values.name,
          modelId: values.modelId,
          protocol: values.protocol as AudioProtocol,
          source:
            values.sourceKind === 'channel'
              ? {
                  kind: 'channel',
                  channelId: values.channelId,
                  tokenId: values.tokenId,
                }
              : {
                  kind: 'custom',
                  baseUrl: values.baseUrl,
                  apiKey: values.apiKey,
                },
          outputFormats: parseList(values.optionTexts.outputFormats ?? ''),
          sampleRates: parseList(values.optionTexts.sampleRates ?? '')
            .map(Number)
            .filter(number => Number.isFinite(number) && number > 0),
          targetLanguages: parseList(values.optionTexts.targetLanguages ?? ''),
        })
      }
      onImport={onSaveMany}
    />
  )
}
